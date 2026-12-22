precision highp float;

uniform float hop;
uniform float open;
uniform float time;
uniform float wake;
uniform float zoom;
uniform vec2 gaze;
uniform vec2 size;

const float FLOOR = -9.4;
const float LIFT = 0.34;
const vec3 CHEEK = vec3(1.0, 0.28, 0.37);
const vec3 WARM = vec3(1.0, 0.97, 0.94);

mat2 rotate(float angle) {
  float c = cos(angle);
  float s = sin(angle);
  return mat2(c, -s, s, c);
}

float blend(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.0) / k;
  return min(a, b) - h * h * k * 0.25;
}

float leg(vec2 p, float x, float top) {
  return length(vec2(p.x - x, p.y - clamp(p.y, -4.75, top))) - 2.0;
}

float outline(vec2 p) {
  p.x = abs(p.x);

  float arch = 2.0 - length(vec2(p.x - 4.0, max(p.y + 2.75, 0.0)));

  float head = blend(
    length(p - vec2(4.8, 1.52)) - 5.25,
    length(p - vec2(-4.8, 1.52)) - 5.25,
    0.5
  );

  float body = max(head, arch);

  if (p.y > -2.75 && p.y < 1.5) {
    float edge = p.x < 4.0 ? -length(p - vec2(0.0, 3.5)) : p.x - 10.0;
    body = min(body, max(arch, edge));
  }

  return min(body, min(leg(p, 0.0, 1.4), leg(p, 8.0, 1.6)));
}

float solid(vec3 p) {
  vec2 d = vec2(outline(p.xy) + 1.7, abs(p.z) - 0.5);
  return min(max(d.x, d.y), 0.0) + length(max(d, 0.0)) - 1.7;
}

vec3 pose(vec3 p) {
  float stretch = 1.0 + clamp(hop, -0.4, 0.3) * 0.35;
  p.y -= sin(time * 1.3) * 0.28 + max(hop, 0.0) * 5.0;
  p.y = (p.y + 6.75) / stretch - 6.75;
  p.x *= sqrt(stretch);
  p.yz = rotate(-gaze.y * 0.13) * p.yz;
  p.xz = rotate(-gaze.x * 0.3) * p.xz;
  return p;
}

float scene(vec3 p) {
  return solid(pose(p)) * 0.85;
}

vec3 normal(vec3 p) {
  vec2 e = vec2(0.02, -0.02);
  return normalize(
    e.xyy * scene(p + e.xyy) +
      e.yyx * scene(p + e.yyx) +
      e.yxy * scene(p + e.yxy) +
      e.x * scene(p + e.x)
  );
}

vec3 face(vec3 p, vec3 color) {
  float cheek = length(vec2(abs(p.x) - 7.0, p.y - 0.75) / vec2(1.15, 0.7));
  color = mix(color, CHEEK * color.r, smoothstep(1.06, 0.94, cheek));

  vec2 eye = p.xy - gaze * 0.7;
  eye = vec2(abs(eye.x) - 4.0, eye.y - 3.0);

  float x = clamp(eye.x, -1.4, 1.4);
  float shut = length(eye - vec2(x, 0.31 * x * x - 0.62)) - 0.46;
  float ink = open > 0.2 ? length(vec2(eye.x, eye.y / open)) - 1.5 : shut;

  return mix(color, vec3(0.003), smoothstep(0.06, -0.06, ink));
}

vec3 shade(vec2 pixel) {
  vec2 uv = (pixel * 2.0 - size) / size.y;
  vec3 origin = vec3(0.0, 1.5, 46.0);
  vec3 ray = normalize(vec3(uv.x * zoom, (uv.y - LIFT) * zoom, -1.0));

  float near = 99.0;
  float travel = 38.0;

  for (int i = 0; i < 56; i++) {
    vec3 p = origin + ray * travel;
    float d = scene(p);

    if (d < 0.01) {
      vec3 n = normal(p);
      float light = dot(n, normalize(vec3(-0.25, 0.75, 0.75))) * 0.5 + 0.5;
      vec3 color = mix(
        vec3(0.6, 0.6, 0.64),
        vec3(0.97, 0.96, 0.94),
        smoothstep(0.15, 0.85, light)
      );
      color *= mix(0.3, 1.0, wake);
      return n.z > 0.05 ? face(pose(p), color) : color;
    }

    near = min(near, d);
    travel += d;

    if (travel > 58.0) break;
  }

  vec3 color = WARM * wake * 0.012 * exp(-near * 0.07);

  if (ray.y < 0.0) {
    vec3 p = origin + ray * ((FLOOR - origin.y) / ray.y);
    float width = 70.0 - clamp(hop, 0.0, 1.0) * 60.0;
    float pool = exp(-p.x * p.x / width - p.z * p.z / 50.0);
    color += WARM * mix(0.02, 0.15, wake) * pool;
  }

  return color *
    (1.0 - smoothstep(0.3, 0.87, uv.y)) *
    smoothstep(-1.0, -0.35, uv.y);
}

float grain(vec2 p) {
  return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
}

void main() {
  vec2 offset = vec2(0.25, 0.12);
  vec3 color =
    (shade(gl_FragCoord.xy + offset) + shade(gl_FragCoord.xy - offset)) * 0.5;
  color = pow(max(color, 0.0), vec3(1.0 / 2.2));
  color +=
    grain(gl_FragCoord.xy + fract(time) * 61.0) *
    0.014 *
    smoothstep(0.0, 0.05, color.g);
  gl_FragColor = vec4(color, 1.0);
}
