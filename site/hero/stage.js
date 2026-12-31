// All that talks to the graphics chip: it draws the threads, lets what is bright glow, and puts both on the canvas.
import { KIND } from "./book.js";
import { BLUR, FINISH, SILK, SQUARE, THREAD } from "./shaders.js";

/** The glow is a small picture: it is soft anyway. */
const SMALLER = 4;

/** Nothing when the browser cannot do it; then the still picture stays. */
export function make_stage(canvas) {
  const gl = canvas.getContext("webgl2", { antialias: false, powerPreference: "low-power" });
  if (!gl) return null;

  function program(points, surface) {
    const made = gl.createProgram();
    for (const [kind, text] of [[gl.VERTEX_SHADER, points], [gl.FRAGMENT_SHADER, surface]]) {
      const shader = gl.createShader(kind);
      gl.shaderSource(shader, text);
      gl.compileShader(shader);
      gl.attachShader(made, shader);
    }
    gl.linkProgram(made);
    if (!gl.getProgramParameter(made, gl.LINK_STATUS)) return null;
    /** Sets values by name, each in the way its type asks for. */
    const set = {};
    for (let i = 0; i < gl.getProgramParameter(made, gl.ACTIVE_UNIFORMS); i++) {
      const { name, type } = gl.getActiveUniform(made, i), at = gl.getUniformLocation(made, name);
      set[name.replace("[0]", "")] = {
        [gl.FLOAT]: (v) => gl.uniform1f(at, v),
        [gl.FLOAT_VEC2]: (v) => gl.uniform2fv(at, v),
        [gl.FLOAT_VEC3]: (v) => gl.uniform3fv(at, v),
        [gl.FLOAT_VEC4]: (v) => gl.uniform4fv(at, v),
        [gl.FLOAT_MAT3]: (v) => gl.uniformMatrix3fv(at, false, v),
        [gl.SAMPLER_2D]: (v) => gl.uniform1i(at, v),
      }[type];
    }
    return (values) => {
      gl.useProgram(made);
      for (const name in values) set[name]?.(values[name]);
    };
  }
  const [thread, blur, finish] = [[THREAD, SILK], [SQUARE, BLUR], [SQUARE, FINISH]].map((both) => program(...both));
  if (!thread || !blur || !finish) return null;

  const picture = () => ({ texture: gl.createTexture(), frame: gl.createFramebuffer() });
  const whole = picture(), glow = [picture(), picture()];
  const fine = gl.createFramebuffer(), color = gl.createRenderbuffer(), depth = gl.createRenderbuffer();
  const nothing = gl.createVertexArray();
  let width, height, small, groups = [];

  function resize_picture({ texture, frame }, w, h) {
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    for (const filter of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, filter, gl.LINEAR);
    for (const wrap of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, wrap, gl.CLAMP_TO_EDGE);
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
  }
  /** Fine threads need four samples for each pixel. */
  function resize_fine(buffer, place, format) {
    gl.bindRenderbuffer(gl.RENDERBUFFER, buffer);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, Math.min(4, gl.getParameter(gl.MAX_SAMPLES)), format, width, height);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, place, gl.RENDERBUFFER, buffer);
  }
  function spread(to, from, x, y, least) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, to.frame);
    gl.bindTexture(gl.TEXTURE_2D, from.texture);
    blur({ way: [x / small[0], y / small[1]], least });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  function draw_threads(view, sheets, share) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, fine);
    gl.viewport(0, 0, width, height);
    gl.enable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.depthFunc(gl.LEQUAL);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(true);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    thread({ ...view, top: sheets.top });
    for (const g of groups) {
      // Fewer threads are thicker, so that they still fill the sheet.
      const part = g.fewer ? share : 1;
      thread({ bend: sheets[g.sheet], sheet: [g.side, g.high, g.thick / part, g.kind], paper: g.color, drain: g.drain, points: g.points });
      gl.depthMask(g.kind !== KIND.shadow);
      gl.bindVertexArray(g.shape);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, g.points * 2, Math.ceil(g.count * part));
    }
  }
  return {
    fill(list) {
      groups = list.map((group) => {
        const shape = gl.createVertexArray();
        gl.bindVertexArray(shape);
        gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
        gl.bufferData(gl.ARRAY_BUFFER, group.data, gl.STATIC_DRAW);
        for (const i of [0, 1]) {
          gl.enableVertexAttribArray(i);
          gl.vertexAttribPointer(i, 4, gl.FLOAT, false, 32, i * 16);
          gl.vertexAttribDivisor(i, 1);
        }
        return { ...group, shape };
      });
    },
    resize(w, h) {
      [width, height] = [canvas.width, canvas.height] = [w, h];
      small = [Math.ceil(w / SMALLER), Math.ceil(h / SMALLER)];
      resize_picture(whole, w, h);
      for (const one of glow) resize_picture(one, ...small);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fine);
      resize_fine(color, gl.COLOR_ATTACHMENT0, gl.RGBA8);
      resize_fine(depth, gl.DEPTH_ATTACHMENT, gl.DEPTH_COMPONENT24);
    },
    /** `share` is the part of the threads that is drawn. */
    draw(view, sheets, share) {
      draw_threads(view, sheets, share);
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, fine);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, whole.frame);
      gl.blitFramebuffer(0, 0, width, height, 0, 0, width, height, gl.COLOR_BUFFER_BIT, gl.NEAREST);

      gl.disable(gl.DEPTH_TEST);
      gl.disable(gl.BLEND);
      gl.bindVertexArray(nothing);
      gl.viewport(0, 0, ...small);
      spread(glow[0], whole, 1, 0, 0.6);
      spread(glow[1], glow[0], 0, 1, 0);
      spread(glow[0], glow[1], 2.6, 0, 0);
      spread(glow[1], glow[0], 0, 2.6, 0);

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, width, height);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, glow[1].texture);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, whole.texture);
      finish({ ...view, picture: 0, glow: 1 });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
  };
}
