#!/usr/bin/env python3

import argparse
import fnmatch
import itertools
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.parse import unquote

CAPTION_FADE = 0.25
CLICKS = {'click', 'double-click', 'secondary-click', 'tap'}
CURSOR = 26
FPS = 60
KEYCAP = 1.2
KEYS = {
    'Backspace': '⌫',
    'Down': '↓',
    'Enter': '↩',
    'Escape': 'esc',
    'Left': '←',
    'Right': '→',
    'Tab': '⇥',
    'Up': '↑',
}
LIGHTS = [(27, '#ff5f57'), (50, '#febc2e'), (73, '#28c840')]
MARGIN = 40
MODIFIERS = [('ctrl', '⌃'), ('alt', '⌥'), ('shift', '⇧'), ('cmd', '⌘')]
OUTPUT = 1.5
OVERLAYS = {'caption', 'zoom'}
PRESS = 0.14
RADIUS = 12
RAMP = 0.7
RIPPLE = 0.45
SCALE = 2
STRIP = 84


def fail(message):
    sys.exit(f'error: {message}')


def run(command, env=None):
    result = subprocess.run(
        [str(argument) for argument in command],
        capture_output=True,
        check=False,
        env=env,
        text=True,
    )

    if result.returncode != 0:
        fail(f'`{command[0]}` failed:\n{(result.stderr or result.stdout)[-3000:]}')

    return result.stdout


def font():
    metadata = json.loads(run(['cargo', 'metadata', '--format-version', '1']))

    for package in metadata['packages']:
        if package['name'] == 'rune':
            return Path(package['manifest_path']).parent / 'assets/Inter-Medium.ttf'

    fail('no `rune` package in `cargo metadata`; run from the mikage repository')


def even(value):
    return math.ceil(value / 2) * 2


def frame_of(time):
    return max(0, round(time * FPS))


class App:
    def __init__(self, path, spec, work):
        self.path = path
        self.spec = spec
        self.work = work
        self.realtime = spec.get('realtime', False)

    def capture(self, events, times, duration, video=None):
        tree = self.work / 'tree.json'

        script = self.work / 'script.json'

        script.write_text(json.dumps(events))

        width, height = self.spec['size']

        command = [
            self.path,
            '--script', script,
            '--duration', duration,
            '--size', f'{width}x{height}',
            '--scale', SCALE,
            '--theme', self.spec['theme'],
            '--tree', tree,
        ]

        if times:
            command += ['--tree-at', ','.join(f'{time:.4f}' for time in times)]

        if 'scene' in self.spec:
            command += ['--scene', self.spec['scene']]

        if self.realtime:
            command += ['--realtime']

        if video:
            command += ['--video', video, '--crf', 12]

        env = dict(os.environ)

        if not self.realtime:
            env['MIKAGE_CONFIG'] = tempfile.mkdtemp(dir=self.work)

            if 'scene' not in self.spec:
                env['MIKAGE_DEMO'] = '1'

        run(command, env)

        return [
            self.elements(self.work / f'tree.{index}.json')
            for index in range(len(times))
        ]

    def elements(self, path):
        elements = {}

        for element in json.loads(path.read_text())['elements']:
            name = element['path'].rsplit('/', 1)[-1]

            if name.startswith('#!'):
                name = unquote(name[2:])
            elif name.startswith('#'):
                continue

            elements.setdefault(name, element['rect'])

        return elements


def locate(elements, pattern, time):
    if pattern in elements:
        return elements[pattern]

    matches = [key for key in elements if fnmatch.fnmatchcase(key, pattern)]

    if matches:
        return elements[matches[0]]

    fail(f'no element `{pattern}` at {time:.2f}s; elements: {", ".join(sorted(elements))}')


def center(rect, size):
    left, top = max(rect[0], 0), max(rect[1], 0)
    right = min(rect[0] + rect[2], size[0])
    bottom = min(rect[1] + rect[3], size[1])
    return (left + right) / 2, (top + bottom) / 2


def before(event):
    return max(0, event['t'] - 2 / FPS)


def is_glob(value):
    return isinstance(value, str) and any(character in value for character in '*?[')


def resolve(app, events):
    resolved = []

    for event in events:
        event = dict(event)

        if is_glob(event.get('to')):
            fail('a drag `to` must be an exact key; use `dx` and `dy` instead')

        if is_glob(event.get('key')):
            if app.realtime:
                fail(f'`{event["key"]}`: use exact keys with `realtime`, whose ids are stable')

            time = before(event)

            elements = app.capture(resolved, [time], time + 0.1)[0]

            x, y = center(locate(elements, event.pop('key'), time), app.spec['size'])

            event.update(x=round(x, 2), y=round(y, 2))

        resolved.append(event)

    return resolved


def ease(variable, start, duration):
    return (
        f'(st(0,clip(({variable}-{start:.4f})/{duration:.4f},0,1));'
        'ld(0)*ld(0)*ld(0)*(ld(0)*(ld(0)*6-15)+10))'
    )


def animate(variable, initial, moves):
    return f'{initial:.3f}' + ''.join(
        f'{delta:+.3f}*{ease(variable, start, duration)}'
        for start, duration, delta in moves
        if abs(delta) > 0.001
    )


class Cursor:
    def __init__(self, size):
        self.clicks = []
        self.free = 0
        self.initial = (size[0] * 0.62, size[1] * 0.55)
        self.moves = []
        self.position = self.initial
        self.presses = []

    def expression(self, axis, transform):
        return animate(
            't',
            transform(self.initial[axis]),
            [
                (start, duration, transform(target[axis]) - transform(origin[axis]))
                for start, duration, origin, target in self.moves
            ],
        )

    def glide(self, target, arrival):
        distance = math.dist(self.position, target)

        if distance < 1:
            return

        duration = min(0.3 + distance / 1600, 0.75, max(arrival - self.free, 0.05))

        self.slide(target, max(arrival - duration, 0), duration)

    def press(self, time, duration=PRESS):
        self.clicks.append(time)
        self.presses.append((time - 0.04, time + duration))
        self.free = time + duration

    def slide(self, target, start, duration):
        self.moves.append((start, duration, self.position, target))
        self.position = target
        self.free = start + duration


class Camera:
    def __init__(self, canvas):
        self.canvas = canvas
        self.full = (0, 0, canvas[0])
        self.moves = []
        self.view = self.full

    def expression(self, index):
        return animate(
            f'on/{FPS}',
            self.full[index],
            [(start, RAMP, target[index] - origin[index]) for start, origin, target in self.moves],
        )

    def move(self, start, view):
        self.moves.append((start, self.view, view))
        self.view = view

    def zoom(self, rect, scale):
        x, y, width, height = rect

        if scale is None:
            fit = min(self.canvas[0] / (width * 1.2), self.canvas[1] / (height * 1.2))
            scale = min(max(fit, 1.25), 2.0)

        across, down = self.canvas[0] / scale, self.canvas[1] / scale

        left = min(max(x + width / 2 - across / 2, 0), self.canvas[0] - across)
        top = min(max(y + height / 2 - down / 2, 0), self.canvas[1] - down)

        return left, top, across


class Graph:
    def __init__(self):
        self.filters = []
        self.inputs = []
        self.count = 0
        self.label = '0:v'

    def add(self, *arguments):
        self.inputs += arguments
        self.count += 1
        return self.count

    def then(self, filters):
        self.filters.append(f'[{self.label}]{filters}[v{len(self.filters)}]')
        self.label = f'v{len(self.filters) - 1}'

    def overlay(self, source, filters, options):
        name = f'o{len(self.filters)}'

        self.filters.append(f'{source}{filters}[{name}]')

        self.filters.append(
            f'[{self.label}][{name}]overlay={options}[v{len(self.filters)}]'
        )

        self.label = f'v{len(self.filters) - 1}'

    def pill(self, path, start, end, x, y):
        duration = end - start

        index = self.add('-loop', '1', '-framerate', str(FPS), '-t', f'{duration:.4f}', '-i', path)

        self.overlay(
            f'[{index}:v]',
            f'format=rgba,fade=in:st=0:d={CAPTION_FADE}:alpha=1,'
            f'fade=out:st={duration - CAPTION_FADE:.4f}:d={CAPTION_FADE}:alpha=1,'
            f'setpts=PTS+{start:.4f}/TB',
            f"x='{x}':y='{y}+10*(1-min((t-{start:.4f})/{CAPTION_FADE},1))'"
            ':eval=frame:eof_action=pass',
        )


def backdrop(path, size, window, theme):
    outer, inner, rim, shadow = {
        'dark': ('#2b2b30', '#161618', 'rgba(255,255,255,0.18)', 70),
        'light': ('#f1f1f3', '#d6d6dc', 'rgba(0,0,0,0.12)', 35),
    }[theme]

    left, top, right, bottom = window

    box = f'roundrectangle {left},{top} {right - 1},{bottom - 1} {RADIUS * SCALE},{RADIUS * SCALE}'

    dimensions = f'{size[0]}x{size[1]}'

    lights = []

    for offset, color in LIGHTS:
        x, y = left + offset * SCALE, top + 26 * SCALE
        lights += ['-fill', color, '-draw', f'circle {x},{y} {x + 6 * SCALE},{y}']

    run([
        'magick', '-size', dimensions, f'gradient:{outer}-{inner}', '-alpha', 'set',
        '(', '-size', dimensions, 'xc:none', '-fill', f'rgba(0,0,0,{shadow / 100})', '-draw', box,
        '-resize', '25%', '-blur', '0x9', '-resize', f'{dimensions}!', '-roll', '+0+20', ')',
        '-composite',
        '(', '-size', dimensions, 'xc:none', '-fill', 'white', '-draw', box, ')',
        '-compose', 'DstOut', '-composite', '-compose', 'Over',
        *lights, '-fill', 'none', '-stroke', rim, '-strokewidth', '2', '-draw', box,
        f'PNG32:{path}',
    ])


def label(path, text, typeface, limit):
    size = round(19 * OUTPUT)

    text = text.replace('\\', '\\\\').replace('%', '%%')

    source = ['-background', 'none', '-fill', 'white', '-font', typeface, '-pointsize', size]

    width, height = map(
        int,
        run(['magick', *source, f'label:{text}', '-format', '%w %h', 'info:']).split(),
    )

    width, height = max(width + round(32 * OUTPUT), height + 24), height + round(16 * OUTPUT)

    if width > limit:
        fail(f'caption is too long to fit: {text}')

    run([
        'magick', '-size', f'{width}x{height}', 'xc:none',
        '-fill', 'rgba(18,18,20,0.94)', '-stroke', 'rgba(255,255,255,0.2)', '-strokewidth', '1.5',
        '-draw', f'roundrectangle 1,1 {width - 2},{height - 2} {10 * OUTPUT},{10 * OUTPUT}',
        '-stroke', 'none', '-gravity', 'center',
        '(', *source, f'label:{text}', ')', '-composite', f'PNG32:{path}',
    ])


def pointer(path, scale):
    unit = CURSOR * SCALE / 20 * scale
    side = CURSOR * SCALE * 2
    inset = CURSOR * SCALE // 4

    points = [(0, 0), (0, 16.5), (3.9, 12.9), (6.4, 18.8), (9.1, 17.7), (6.6, 11.9), (11.8, 11.9)]

    shape = ' '.join(f'{x * unit + inset:.2f},{y * unit + inset:.2f}' for x, y in points)

    arrow = [
        '-fill', 'black', '-stroke', 'white', '-strokewidth', f'{unit * 1.3:.2f}',
        '-draw', f'stroke-linejoin round polygon {shape}',
    ]

    run([
        'magick', '-size', f'{side}x{side}', 'xc:none', *arrow,
        '(', '+clone', '-background', 'black', '-shadow', '45x4+0+4', ')',
        '+swap', '-background', 'none', '-layers', 'merge', '-crop',
        f'{side}x{side}+0+0', '+repage', '-extent', f'{side}x{side}', f'PNG32:{path}',
    ])

    return inset


def chord(event):
    name = event['name']

    return ''.join(symbol for modifier, symbol in MODIFIERS if event.get(modifier)) + KEYS.get(
        name, name.upper() if len(name) == 1 else name
    )


def finish(event):
    kind = event.get('type', 'tap')

    if kind == 'type':
        return event['t'] + len(event['text']) * event.get('every', 0.035)

    if kind in OVERLAYS:
        return event['until']

    return event['t'] + event.get('dur', 0.3)


def load(path):
    spec = json.loads(Path(path).read_text())

    unknown = spec.keys() - {'duration', 'fade', 'realtime', 'scene', 'size', 'steps', 'theme'}

    if unknown:
        fail(f'unknown fields: {", ".join(sorted(unknown))}')

    spec.setdefault('fade', [0, 0.4])
    spec.setdefault('size', [1200, 750])
    spec.setdefault('theme', 'dark')

    spec['steps'].sort(key=lambda step: step['t'])

    for step in spec['steps']:
        if step.get('type') in OVERLAYS and step.get('until', 0) < step['t'] + 2 * CAPTION_FADE:
            fail(f'{step["type"]} at {step["t"]}s needs `until` at least {2 * CAPTION_FADE}s later')

    captions = [step for step in spec['steps'] if step.get('type') == 'caption']

    for first, second in itertools.pairwise(captions):
        if second['t'] < first['until']:
            fail(f'captions overlap at {second["t"]}s')

    spec.setdefault('duration', max(map(finish, spec['steps']), default=0) + 1.2)

    return spec


def steer(camera, zooms, spec, trees, place):
    for index, (zoom, elements) in enumerate(zip(zooms, trees)):
        start = zoom['t']

        if camera.moves and start < camera.moves[-1][0] + RAMP:
            fail(f'zoom at {start}s starts within {RAMP}s of the last camera move')

        rect = locate(elements, zoom['key'], start + RAMP)

        x, y = place(0, rect[0]), place(1, rect[1])

        camera.move(start, camera.zoom((x, y, rect[2] * SCALE, rect[3] * SCALE), zoom.get('scale')))

        following = zooms[index + 1]['t'] if index + 1 < len(zooms) else math.inf

        if zoom['until'] < start + RAMP:
            fail(f'zoom at {start}s needs `until` at least {RAMP}s later')

        if following < zoom['until']:
            fail(f'zooms overlap at {following}s')

        if following < zoom['until'] + RAMP:
            continue

        if zoom['until'] < spec['duration']:
            camera.move(zoom['until'], camera.full)


def track(cursor, events, trees, size):
    for event, elements in zip(events, trees):
        time = event['t']

        if 'key' in event:
            target = center(locate(elements, event['key'], time), size)
        else:
            target = (event['x'], event['y'])

        cursor.glide(target, time - 0.05)

        kind = event.get('type', 'tap')

        if kind in CLICKS:
            cursor.press(time)

            if kind == 'double-click':
                cursor.press(time + event.get('gap', 0.15))
        elif kind == 'drag':
            duration = event.get('dur', 0.3)

            cursor.press(time, duration)

            if 'to' in event:
                target = center(locate(elements, event['to'], time), size)
            else:
                target = (target[0] + event.get('dx', 0), target[1] + event.get('dy', 0))

            cursor.slide(target, time, duration)


def hover(events):
    script, last = [], 0

    for event in events:
        kind = event.get('type', 'tap')

        time = event['t'] - 0.1

        if kind in CLICKS | {'drag'} and time > last:
            place = {name: event[name] for name in ('key', 'x', 'y') if name in event}
            script.append({'t': round(time, 4), 'type': 'move', **place})

        script.append(event)

        last = finish(event)

    return script


def compose(spec, raw, cursor, camera, canvas, window, output, work, typeface):
    dimensions = [even(side / SCALE * OUTPUT) for side in canvas]

    graph = Graph()

    backdrop(work / 'backdrop.png', canvas, window, spec['theme'])

    graph.then(f'pad={canvas[0]}:{canvas[1]}:{window[0]}:{window[1]}')

    graph.overlay(f'[{graph.add("-i", work / "backdrop.png")}:v]', 'format=rgba', 'format=yuv444')

    if cursor.moves or cursor.clicks:
        inset = pointer(work / 'cursor.png', 1)

        pointer(work / 'pressed.png', 0.84)

        x = cursor.expression(0, lambda value: window[0] + value * SCALE)
        y = cursor.expression(1, lambda value: window[1] + value * SCALE)

        side = 128

        shade = 255 if spec['theme'] == 'dark' else 0

        for click in cursor.clicks:
            ring = f'(10+46*sqrt(T/{RIPPLE}))'

            distance = f'hypot(X-{side // 2},Y-{side // 2})'

            graph.overlay(
                '',
                f'color=black:s={side}x{side}:r={FPS}:d={RIPPLE},format=rgba,'
                f"geq=r={shade}:g={shade}:b={shade}:a='(1-T/{RIPPLE})*(200*clip(3-abs({distance}-{ring}),0,1)"
                f"+50*lt({distance},{ring}))',setpts=PTS+{click:.4f}/TB",
                f"x='{x}-{side // 2}':y='{y}-{side // 2}':eval=frame:eof_action=pass:format=yuv444",
            )

        pressed = '+'.join(f'between(t,{start:.4f},{end:.4f})' for start, end in cursor.presses) or '0'

        for name, enable in (('cursor', f'not({pressed})'), ('pressed', pressed)):
            index = graph.add('-i', work / f'{name}.png')

            graph.overlay(
                f'[{index}:v]',
                'format=rgba',
                f"x='{x}-{inset}':y='{y}-{inset}':eval=frame:format=yuv444:enable='{enable}'",
            )

    if camera.moves:
        left, top, across = (camera.expression(index) for index in range(3))

        down = f'({across})*{canvas[1] / canvas[0]:.6f}'

        graph.then(
            f"perspective=x0='{left}':y0='{top}':x1='{left}+{across}':y1='{top}'"
            f":x2='{left}':y2='{top}+{down}':x3='{left}+{across}':y3='{top}+{down}'"
            ':interpolation=cubic:eval=frame'
        )

    graph.then(f'scale={dimensions[0]}:{dimensions[1]}:flags=lanczos')

    middle = dimensions[1] - round(STRIP * OUTPUT / 2)

    for index, step in enumerate(spec['steps']):
        kind = step.get('type', 'tap')

        path = work / f'label-{index}.png'

        if kind == 'caption':
            label(path, step['text'], typeface, dimensions[0] * 0.8)
            graph.pill(path, step['t'], step['until'], '(W-w)/2', f'{middle}-h/2')
        elif kind == 'key':
            label(path, chord(step), typeface, dimensions[0] * 0.8)
            right = round(MARGIN * OUTPUT)
            graph.pill(path, step['t'], step['t'] + KEYCAP, f'W-w-{right}', f'{middle}-h/2')

    appear, vanish = spec['fade']

    if appear:
        graph.then(f'fade=in:st=0:d={appear}')

    if vanish:
        graph.then(f'fade=out:st={spec["duration"] - vanish:.4f}:d={vanish}')

    run([
        'ffmpeg', '-y', '-v', 'error', '-i', raw, *graph.inputs,
        '-filter_complex', ';'.join(graph.filters),
        '-map', f'[{graph.label}]', '-t', f'{spec["duration"]:.4f}', '-r', FPS,
        '-c:v', 'libx264', '-preset', 'medium', '-crf', 20, '-pix_fmt', 'yuv420p',
        '-movflags', '+faststart', output,
    ])


def record(app, spec, output, work):
    size = spec['size']

    window = [
        MARGIN * SCALE,
        MARGIN * SCALE,
        (MARGIN + size[0]) * SCALE,
        (MARGIN + size[1]) * SCALE,
    ]

    canvas = [window[2] + MARGIN * SCALE, window[3] + STRIP * SCALE]

    zooms = [step for step in spec['steps'] if step.get('type') == 'zoom']

    events = resolve(app, [step for step in spec['steps'] if step.get('type') not in OVERLAYS])

    aimed = [event for event in events if 'key' in event or 'x' in event]

    times = [before(event) for event in aimed]

    times += [min(zoom['t'] + RAMP, spec['duration'] - 2 / FPS) for zoom in zooms]

    raw = work / 'raw.mp4'

    trees = app.capture(hover(events), times, spec['duration'], raw)

    cursor = Cursor(size)

    track(cursor, aimed, trees, size)

    camera = Camera(canvas)

    steer(camera, zooms, spec, trees[len(aimed):], lambda axis, value: window[axis] + value * SCALE)

    compose(spec, raw, cursor, camera, canvas, window, output, work, font())


def sheet(output, duration):
    path = output.with_suffix('.png')

    run([
        'ffmpeg', '-y', '-v', 'error', '-i', output,
        '-vf', f'fps=12/{duration},scale=640:-2,tile=3x4', '-frames:v', 1, path,
    ])

    return path


def main():
    parser = argparse.ArgumentParser(description='Record a demo of the mikage app for a pull request.')
    parser.add_argument('spec', help='JSON timeline')
    parser.add_argument('output', type=Path, help='MP4 to write; a contact sheet goes beside it')
    parser.add_argument('--app', default='target/debug/mikage-desktop', type=Path)

    arguments = parser.parse_args()

    for tool in ('cargo', 'ffmpeg', 'magick'):
        if shutil.which(tool) is None:
            fail(f'`{tool}` not found')

    if not arguments.app.exists():
        fail(f'no app at `{arguments.app}`; run `cargo build -p mikage-desktop`')

    spec = load(arguments.spec)

    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        record(App(arguments.app.resolve(), spec, work), spec, arguments.output, work)

    size = arguments.output.stat().st_size / 1e6

    print(f'{arguments.output} ({spec["duration"]:.1f}s, {size:.1f} MB)')
    print(sheet(arguments.output, spec['duration']))


main()
