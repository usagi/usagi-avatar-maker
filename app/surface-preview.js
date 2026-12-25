// A plain look at an exported surface: the triangles with their colours under a soft light,
// turned by dragging. It shows the shape and colour that go into the file, not the fur.

const VERTEX = `#version 300 es
in vec3 p; in vec3 n; in vec3 c;
uniform mat4 view;
out vec3 normal; out vec3 colour;
void main() { normal = n; colour = c; gl_Position = view * vec4(p, 1.); }`;
const FRAGMENT = `#version 300 es
precision mediump float;
in vec3 normal; in vec3 colour;
uniform vec3 light;
out vec4 o;
void main() {
  vec3 n = normalize(normal);
  if (!gl_FrontFacing) n = -n;
  float lit = .62 + .30 * max(dot(n, light), 0.) + .08 * n.y;
  o = vec4(colour * lit, 1.);
}`;

function multiply(a, b) {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++)
    out[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
  return out;
}
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = a => { const l = Math.hypot(...a); return [a[0] / l, a[1] / l, a[2] / l]; };

/** Column-major view-projection matrix of a camera at `eye` looking at `centre`, y up. */
export function camera(eye, centre, fovY, aspect, near, far) {
  const f = unit(sub(centre, eye)), s = unit(cross(f, [0, 1, 0])), u = cross(s, f);
  const look = new Float32Array([s[0], u[0], -f[0], 0, s[1], u[1], -f[1], 0, s[2], u[2], -f[2], 0, -dot(s, eye), -dot(u, eye), dot(f, eye), 1]);
  const t = 1 / Math.tan(fovY / 2);
  const lens = new Float32Array([t / aspect, 0, 0, 0, 0, t, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, 2 * far * near / (near - far), 0]);
  return multiply(lens, look);
}

/** Lowest and highest corner of the positions in a row of nine numbers a vertex. */
export function bounds(vertices) {
  const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < vertices.length; i += 9) for (let k = 0; k < 3; k++) {
    low[k] = Math.min(low[k], vertices[i + k]);
    high[k] = Math.max(high[k], vertices[i + k]);
  }
  return [low, high];
}

/** Draw on `canvas`. Returns `show({vertices, triangles})`, `clear()` and `draw()`. `follow(matrix, w, h)`
 * hears each view as WebGPU has it, with depths from 0 to 1, for fur drawn over the surface. */
export function mountSurfacePreview(canvas, follow) {
  const gl = canvas.getContext("webgl2", { alpha: true, antialias: true, premultipliedAlpha: true });
  if (!gl) throw new Error("WebGL2 を使えない");
  const program = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader));
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program));
  const array = gl.createVertexArray(), points = gl.createBuffer(), corners = gl.createBuffer();
  gl.bindVertexArray(array);
  gl.bindBuffer(gl.ARRAY_BUFFER, points);
  for (const [k, name] of ["p", "n", "c"].entries()) {
    const at = gl.getAttribLocation(program, name);
    gl.enableVertexAttribArray(at);
    gl.vertexAttribPointer(at, 3, gl.FLOAT, false, 36, 12 * k);
  }
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, corners);
  let count = 0, centre = [0, 0, 0], reach = 1, yaw = 0.75, pitch = 0.08;
  function draw() {
    const ratio = Math.min(devicePixelRatio, 2);
    const w = Math.max(1, Math.round(canvas.clientWidth * ratio)), h = Math.max(1, Math.round(canvas.clientHeight * ratio));
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    if (!count) return;
    const fov = 0.5, aspect = w / h;
    // Far enough for the whole height, and for the whole width on a narrow canvas.
    const distance = reach / Math.tan(fov / 2) / Math.min(1, aspect) * 1.12;
    const eye = [centre[0] + distance * Math.sin(yaw) * Math.cos(pitch), centre[1] + distance * Math.sin(pitch), centre[2] + distance * Math.cos(yaw) * Math.cos(pitch)];
    gl.useProgram(program);
    const view = camera(eye, centre, fov, aspect, distance * 0.05, distance * 4);
    gl.uniformMatrix4fv(gl.getUniformLocation(program, "view"), false, view);
    gl.uniform3fv(gl.getUniformLocation(program, "light"), unit([Math.sin(yaw + 0.7), 0.9, Math.cos(yaw + 0.7)]));
    gl.enable(gl.DEPTH_TEST);
    gl.bindVertexArray(array);
    gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_INT, 0);
    if (follow) follow(view.map((v, i) => i % 4 === 2 ? (v + view[i + 1]) / 2 : v), w, h);
  }
  let drag = null;
  canvas.onpointerdown = event => { if (event.button === 0) { canvas.setPointerCapture(event.pointerId); drag = { id: event.pointerId, x: event.clientX, y: event.clientY }; } };
  canvas.onpointermove = event => {
    if (drag?.id !== event.pointerId) return;
    yaw -= (event.clientX - drag.x) * 0.009;
    pitch = Math.max(-1.2, Math.min(1.2, pitch + (event.clientY - drag.y) * 0.009));
    drag.x = event.clientX; drag.y = event.clientY;
    draw();
  };
  canvas.onlostpointercapture = () => { drag = null; };
  new ResizeObserver(draw).observe(canvas);
  return {
    show({ vertices, triangles }) {
      gl.bindVertexArray(array);
      gl.bindBuffer(gl.ARRAY_BUFFER, points);
      gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
      count = triangles.length;
      const [low, high] = bounds(vertices);
      centre = low.map((v, k) => (v + high[k]) / 2);
      reach = Math.hypot(...sub(high, low)) / 2;
      draw();
    },
    clear() { count = 0; draw(); },
    draw,
  };
}
