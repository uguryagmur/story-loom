// The opening as a function of the time: the same time gives the same picture.
import { HIGH, ROWS, mix, span, pose as poseAt, sheet, camera, woven, pass } from "./shape.js";
import { cloth, shed } from "./cloth.js";
import { shadow, cover, stack, paper, shade, ribbons } from "./book.js";
import { flight, nibAt, nib } from "./nib.js";

/** `view` says where the middle is and how many points one unit has; `mouse` lights the lines. */
export function draw(ctx, t, view, mouse) {
  const pose = poseAt(t), loose = span(t, woven, 4.25);
  const scene = {
    ctx, t, view, mouse, pose, place: camera(pose, view), pages: [sheet(pose, -1, 1), sheet(pose, 1, 1)],
    // From where to where the thread of each row lies on both pages.
    left: [], right: [],
    // The rods, and with them the ends of the warp, come in to the edge of the page.
    top: mix(HIGH + 1.4, HIGH, loose), foot: mix(-1.4, 0, loose),
  };
  shadow(scene);
  cover(scene);
  stack(scene);
  paper(scene);
  const fly = flight(t), weaving = t < woven;
  if (weaving) cloth(scene, pass(0, t) < 0 ? -1 : fly.row, fly.back);
  else cloth(scene, ROWS, 0);
  shade(scene);
  ribbons(scene);
  nib(scene, nibAt(scene));
  if (weaving) shed(scene, fly.row, fly.x - 2.6, fly.x + 2.6);
}
