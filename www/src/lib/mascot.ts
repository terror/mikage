import FRAGMENT from './mascot.glsl?raw';
import { Spring } from './spring';

const VERTEX =
  'attribute vec2 corner; void main() { gl_Position = vec4(corner, 0.0, 1.0); }';

const REDUCED = '(prefers-reduced-motion: reduce)';

const clamp = (value: number) => Math.max(-1, Math.min(1, value));

function blink(now: number) {
  const phase = (now % 4700) / 4700;
  return phase > 0.965 ? Math.abs((phase - 0.9825) / 0.0175) : 1;
}

function link(gl: WebGLRenderingContext) {
  const program = gl.createProgram();

  for (const [type, source] of [
    [gl.VERTEX_SHADER, VERTEX],
    [gl.FRAGMENT_SHADER, FRAGMENT],
  ] as const) {
    const shader = gl.createShader(type);
    if (!shader) return null;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
    gl.deleteShader(shader);
  }

  gl.linkProgram(program);

  return gl.getProgramParameter(program, gl.LINK_STATUS) ? program : null;
}

export class Mascot {
  private readonly hop = new Spring(0, 150, 11);
  private readonly open = new Spring(0, 120, 20);
  private readonly wake = new Spring(0, 14, 6);
  private readonly x = new Spring(0, 60, 13);
  private readonly y = new Spring(0, 60, 13);

  private readonly places = new Map<string, WebGLUniformLocation | null>();
  private readonly reduced = window.matchMedia(REDUCED);
  private readonly watcher: IntersectionObserver;

  private frame = 0;
  private last = 0;
  private timer = 0;

  static start(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext('webgl', { alpha: false, antialias: false });
    const program = gl && link(gl);
    return program ? new Mascot(canvas, gl, program) : null;
  }

  private constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly gl: WebGLRenderingContext,
    private readonly program: WebGLProgram
  ) {
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, 3, -1, -1, 3]),
      gl.STATIC_DRAW
    );

    const corner = gl.getAttribLocation(program, 'corner');
    gl.enableVertexAttribArray(corner);
    gl.vertexAttribPointer(corner, 2, gl.FLOAT, false, 0, 0);

    this.watcher = new IntersectionObserver(([entry]) => {
      cancelAnimationFrame(this.frame);
      if (entry.isIntersecting) this.frame = requestAnimationFrame(this.draw);
    });
    this.watcher.observe(canvas);

    window.addEventListener('pointermove', this.follow);

    this.timer = window.setTimeout(
      () => {
        this.open.goal = 1;
        this.wake.goal = 1;
        this.hop.speed = 4;
      },
      this.reduced.matches ? 0 : 900
    );
  }

  poke() {
    this.hop.speed = 7;
  }

  stop() {
    cancelAnimationFrame(this.frame);
    window.clearTimeout(this.timer);
    window.removeEventListener('pointermove', this.follow);
    this.watcher.disconnect();
    this.gl.deleteProgram(this.program);
  }

  private readonly draw = (now: number) => {
    const { canvas, gl } = this;

    const seconds = Math.min(0.032, (now - this.last) / 1000);
    this.last = now;

    const still = this.reduced.matches;

    for (const spring of [this.hop, this.open, this.wake, this.x, this.y]) {
      if (still) spring.settle();
      else spring.step(seconds);
    }

    const ratio = Math.min(window.devicePixelRatio, 2);
    const width = Math.round(canvas.clientWidth * ratio);
    const height = Math.round(canvas.clientHeight * ratio);

    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
      gl.viewport(0, 0, width, height);
    }

    this.set('gaze', this.x.value, this.y.value);
    this.set('hop', this.hop.value);
    this.set('open', Math.min(this.open.value, 1) * (still ? 1 : blink(now)));
    this.set('size', width, height);
    this.set('time', still ? 0 : now / 1000);
    this.set('wake', Math.max(this.wake.value, 0));
    this.set('zoom', Math.max(0.424, (0.27 * height) / width));

    gl.drawArrays(gl.TRIANGLES, 0, 3);

    this.frame = requestAnimationFrame(this.draw);
  };

  private readonly follow = (event: PointerEvent) => {
    const { height, left, top, width } = this.canvas.getBoundingClientRect();
    this.x.goal = clamp((event.clientX - left - width / 2) / 620);
    this.y.goal = clamp((top + height * 0.37 - event.clientY) / 420);
  };

  private set(name: string, x: number, y?: number) {
    const place =
      this.places.get(name) ?? this.gl.getUniformLocation(this.program, name);

    this.places.set(name, place);

    if (y === undefined) this.gl.uniform1f(place, x);
    else this.gl.uniform2f(place, x, y);
  }
}
