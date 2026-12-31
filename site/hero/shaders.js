// The threads are ribbons whose points are worked out on the graphics chip. Every thread has one way:
// from beyond the edge of the screen in a current to the fold of the book, and from there over its sheet.
export const THREAD = `#version 300 es
precision highp float;
layout(location = 0) in vec4 place;   // row on the sheet 0..1, chance 0..1, current, 1 when it stays in its current
layout(location = 1) in vec4 dye;     // colour, delay in seconds
uniform vec2 size, middle;            // in points
uniform float unit, sharp, time, clock, points;
uniform mat3 turn;
uniform vec3 from[18], over[18], down[18];
uniform vec2 bend[3];                 // the sheet seen from its foot: a curve that begins in the fold
uniform vec2 top[3];
uniform vec4 sheet;                   // side -1 or 1, half depth, half width of a thread, kind
uniform vec3 pointer;                 // in points, force
uniform vec3 paper;
uniform float drain;                  // how much of its colour a thread loses on the sheet
out vec3 color; out float across, on_page, reach, half_px; out vec2 at; flat out float chance;
const float WAY = 3.4;

float hash(float n) { return fract(sin(n * 91.345) * 47453.5453); }
vec2 curve(vec2 a, vec2 b, vec2 c, float t) {
  float u = 1.0 - t;
  return 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * c;
}
vec3 on_sheet(float t) {
  vec2 p = curve(bend[0], bend[1], bend[2], t);
  float z = mix(-1.0, 1.0, place.x) * sheet.y;
  if (sheet.w == 1.0) z = sheet.y;                    // the foot of its sheet
  if (sheet.w == 2.0) {                               // writing
    float word = floor(t * 80.0), tall = 0.5 + 0.5 * hash(word + place.x * 57.0);
    z += sin(t * 420.0 + sin(t * 70.0 + place.y * 40.0) * 1.6) * 0.016 * tall;
    p.x += cos(t * 420.0) * 0.007; p.y += 0.007;
  }
  return turn * vec3(p.x * sheet.x, p.y, z);
}
vec3 in_current(float t, vec3 end) {
  int k = int(place.z);
  float u = 1.0 - t, loose = pow(u, 0.8);
  vec3 p = u * u * u * from[k] + 3.0 * u * u * t * over[k] + 3.0 * u * t * t * down[k] + t * t * t * end;
  // The threads of a current turn about each other, as in a rope.
  float angle = place.y * 6.283 + t * 4.0 + clock * 0.1 + float(k), wide = (0.04 + 0.5 * pow(hash(place.y + 3.0), 1.6) + 0.4 * step(0.95, hash(place.y + 13.0))) * loose;
  p += vec3(cos(angle) * 0.5, sin(angle), cos(angle) * 1.2) * wide;
  float phase = float(k) * 2.1, free = loose * t;
  p.y += free * (sin(t * 6.0 - clock * 0.5 + phase) * 0.26 + sin(t * 13.0 - clock * 0.7 + place.y * 1.6 + phase) * 0.07);
  p.x += free * sin(t * 5.0 + clock * 0.35 + phase * 1.7) * 0.14;
  return p;
}
vec3 way(float q, vec3 fold) { return q < WAY ? in_current(q / WAY, fold) : on_sheet(q - WAY); }
vec3 to_screen(vec3 p) {
  float near = 1.0 / (1.0 - p.z * 0.17);
  return vec3(middle + vec2(p.x, -p.y) * unit * near, near);
}
/** Where the shadow of a point falls on the open pages. */
vec4 fallen(vec3 p) {
  vec3 q = transpose(turn) * p;
  q.xz += vec2(0.10, 0.05) * q.y;
  float x = abs(q.x), t = x;
  for (int i = 0; i < 4; i++) t += (x - curve(top[0], top[1], top[2], t).x) * 0.7;
  float height = curve(top[0], top[1], top[2], t).y, above = q.y - height;
  float inside = (1.0 - smoothstep(0.94, 1.0, x)) * (1.0 - smoothstep(sheet.y - 0.03, sheet.y, abs(q.z)));
  float falls = inside * smoothstep(0.0, 0.05, above) * (1.0 - smoothstep(0.1, 1.3, above));
  return vec4(turn * vec3(q.x, height + 0.004, q.z), falls);
}
void main() {
  float s = float(gl_VertexID >> 1) / (points - 1.0);
  across = float(gl_VertexID & 1) * 2.0 - 1.0;
  float age = clamp((time - dye.w) / 4.2, 0.0, 1.0), late = clamp((time - dye.w - 1.2) / 4.0, 0.0, 1.0);
  float head = (WAY + 1.0) * (1.0 - pow(1.0 - age, 1.7));
  float tail = place.w > 0.5 ? 0.0 : min(head, WAY * (1.0 - pow(1.0 - late, 1.7)));
  float q = mix(tail, head, s);
  bool shadow = sheet.w == 3.0, writing = sheet.w == 2.0, foot = sheet.w == 1.0;
  if (shadow) q = min(q, WAY);
  float near = writing ? 0.0005 : 0.012;
  vec3 fold = on_sheet(0.0), a = way(max(q - near, 0.0), fold), b = way(min(q + near, WAY + 1.0), fold);
  float falls = 1.0;
  if (shadow) { vec4 on = fallen(b); b = on.xyz; on = fallen(a); a = on.xyz; falls = on.w; }
  vec3 p = (a + b) * 0.5, along = normalize(b - a + 1e-5);
  vec3 sa = to_screen(a), sb = to_screen(b), sp = to_screen(p);
  vec2 dir = normalize(sb.xy - sa.xy + 1e-4);
  float page = smoothstep(WAY - 0.02, WAY + 0.06, q), t = clamp(q - WAY, 0.0, 1.0);

  // The pointer moves the threads softly aside, those of the book only a little.
  vec2 off = sp.xy - pointer.xy;
  float far = length(off) / (unit * 0.55);
  sp.xy += off * exp(-far * far) * pointer.z * mix(0.55, 0.03, page);

  float thin = (0.32 + 0.42 * hash(place.y + 7.0)) * sp.z * clamp(unit / 260.0, 0.8, 1.35);
  float wide = mix(thin, sheet.z * unit * sp.z, writing ? 0.0 : page);
  if (writing) wide = max(0.42, unit * 0.0021);
  if (shadow) wide = unit * 0.012;
  wide *= smoothstep(0.0, 0.14, (1.0 - s) + 0.14 * smoothstep(0.7, 1.0, age));
  half_px = max(wide, 0.5 / sharp);
  vec2 xy = sp.xy + vec2(-dir.y, dir.x) * across * (half_px + 0.5 / sharp);

  // Silk is bright where the light glides along the thread, and keeps its colour there.
  vec3 light = normalize(vec3(-0.22, 0.87, 0.5)), between = normalize(light + vec3(0.0, 0.0, 1.0));
  float tl = dot(along, light), th = dot(along, between);
  float lit = sqrt(max(0.0, 1.0 - tl * tl)), shine = pow(max(0.0, 1.0 - th * th), 30.0);
  vec3 normal = normalize(cross(along, turn * vec3(0.0, 0.0, sheet.x)));
  if (normal.y < 0.0) normal = -normal;
  float facing = max(0.0, dot(normal, light)), vary = 0.88 + 0.2 * hash(place.y + 11.0);
  float deep = mix(0.5, 1.0, smoothstep(-1.0, 0.5, p.z));
  vec3 flowing = (dye.rgb * (0.40 + 0.62 * lit) + mix(dye.rgb, vec3(1.0, 0.94, 0.82), 0.4) * shine * 0.55) * deep;
  float pulse = fract(q * 0.22 - clock * 0.06 + place.y * 3.0);
  flowing += dye.rgb * pow(pulse, 24.0) * 0.5;
  vec3 cloth = mix(dye.rgb, paper, drain * smoothstep(0.0, 0.42, t));
  vec3 lying = cloth * vary * (0.35 + 0.63 * facing) * mix(0.30, 1.0, smoothstep(0.0, 0.2, t)) + vec3(1.0, 0.9, 0.7) * shine * 0.10;
  if (writing) lying = paper;
  if (sheet.y > 0.7) lying *= 1.12 + 0.26 * sin(t * 3.4 + place.x * 2.0 + 0.6);
  if (foot) lying = cloth * mix(0.60, 1.02, hash(place.y + 2.0)) * mix(0.4, 1.0, smoothstep(0.0, 0.3, t)) * mix(0.82, 1.0, place.x);
  color = shadow ? vec3(0.0) : mix(flowing, lying, page);
  at = vec2(q, t); chance = place.y; on_page = page;
  reach = wide / half_px * (shadow ? 0.075 * falls * smoothstep(1.8, 3.4, time) : mix(0.9, 1.0, page));
  float lift = shadow ? 0.02 : place.y * (foot ? 0.0015 : 0.004) * page;
  gl_Position = vec4(xy / size * vec2(2.0, -2.0) + vec2(-1.0, 1.0), -(p.z + lift) / 12.0, 1.0);
}`;

export const SILK = `#version 300 es
precision highp float;
in vec3 color; in float across, on_page, reach, half_px; in vec2 at; flat in float chance;
uniform vec2 size; uniform float sharp, head; uniform vec4 text, sheet;
out vec4 paint;
float hash(float n) { return fract(sin(n * 91.345) * 47453.5453); }
void main() {
  float edge = clamp((1.0 - abs(across)) * (half_px + 0.5 / sharp) * sharp, 0.0, 1.0);
  float a = reach * mix(edge, 1.0, on_page * step(sheet.w, 1.5));
  if (sheet.w == 3.0) a = reach * (1.0 - across * across);
  if (sheet.w == 2.0) {               // gaps between the words, and lines that end earlier
    float read = sheet.x > 0.0 ? at.y : 1.16 - at.y, x = (read - 0.24) * 14.0, word = floor(x);
    float gap = 0.12 + 0.2 * hash(word + chance * 99.0), last = 9.0 - floor(8.0 * step(0.75, hash(chance + 5.0)) * hash(chance));
    a *= mix(1.0, smoothstep(0.0, 0.03, fract(x) - gap) * step(word, last - 0.5) * step(0.0, x), on_page);
  }
  // Behind the words the threads in the air are dim; the book is always whole.
  vec2 p = vec2(gl_FragCoord.x, size.y * sharp - gl_FragCoord.y) / sharp, d = max(max(text.xy - p, p - text.zw), 0.0);
  float dim = mix(0.16, 1.0, smoothstep(0.0, 1.0, length(d / vec2(420.0, 130.0)))) * mix(0.25, 1.0, smoothstep(head * 0.7, head * 1.6, p.y));
  a *= mix(dim, 1.0, on_page);
  // Nothing ends in a line where the first screen ends.
  a *= smoothstep(0.0, 130.0, size.y - p.y);
  if (a < 0.01) discard;
  float body = mix(1.0, 0.6 + 0.44 * sqrt(max(0.0, 1.0 - across * across)), clamp(half_px * sharp - 0.5, 0.0, 1.0));
  paint = vec4(color * body * a, a);
}`;

export const SQUARE = `#version 300 es
out vec2 uv;
void main() { uv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0; gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0); }`;

export const BLUR = `#version 300 es
precision highp float;
in vec2 uv; uniform sampler2D picture; uniform vec2 way; uniform float least; out vec4 paint;
vec3 look(float n) { vec3 c = texture(picture, uv + way * n).rgb; return max(c - least, 0.0); }
void main() {
  vec3 c = look(0.0) * 0.196;
  c += (look(1.41) + look(-1.41)) * 0.175; c += (look(3.29) + look(-3.29)) * 0.121;
  c += (look(5.18) + look(-5.18)) * 0.065; c += (look(7.06) + look(-7.06)) * 0.027;
  paint = vec4(c, 1.0);
}`;

export const FINISH = `#version 300 es
precision highp float;
in vec2 uv; uniform sampler2D picture, glow; uniform vec2 size, middle; uniform float unit, shadow, warmth; out vec4 paint;
void main() {
  vec4 c = texture(picture, uv);
  vec2 p = (vec2(uv.x, 1.0 - uv.y) * size - middle) / unit;
  float under = exp(-pow(length((p - vec2(0.05, 0.42)) / vec2(1.25, 0.62)), 2.0) * 1.6) * 0.62 * shadow * smoothstep(0.0, 0.12, uv.y);
  c.a += under * (1.0 - c.a);
  vec3 g = texture(glow, uv).rgb * 0.7;
  // Warm light where all threads meet.
  g += vec3(1.0, 0.76, 0.36) * exp(-dot((p - vec2(0.0, -0.42)) / vec2(0.75, 0.6), (p - vec2(0.0, -0.42)) / vec2(0.75, 0.6))) * 0.20 * warmth;
  c.rgb += g * (1.0 - 0.6 * c.rgb);
  c.a = max(c.a, max(c.r, max(c.g, c.b)));
  // A little grain, or the soft shadow would show rings.
  paint = c + (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 160.0 * step(0.004, c.a);
}`;
