//! Palaces and villas: where the mighty live without a wall around them.

use super::pen::Pen;
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::vec2;

// A chateau: white walls, steep blue roofs, many chimneys.
pub(super) fn chateau(p: &mut Pen) {
    const COLORS: [Tone; 2] = [Tone::Snow, Tone::Deep];
    for x in [-0.66, -0.36, 0.4, 0.7] {
        wall(p, (x - 0.05, 0.9), (0.1, 0.62), Tone::Roof, FINE);
    }
    wall(p, (-0.95, 0.0), (1.9, 0.72), Tone::Snow, LINE);
    roof(p, (0.0, 0.72), (1.95, 0.5), 0.85, Tone::Deep, LINE);
    for x in [-0.58, 0.58] {
        gabled(p, (x, 0.7), (0.24, 0.36), COLORS, FINE);
        panes(p, (x, 0.74), 0.0, 1, (0.08, 0.12), Tone::Ink);
    }
    wall(p, (-0.3, 0.0), (0.6, 1.0), Tone::Snow, LINE);
    roof(p, (0.0, 1.0), (0.7, 0.62), 0.45, Tone::Deep, LINE);
    wall(p, (-0.08, 1.6), (0.16, 0.16), Tone::Snow, FINE);
    cone(p, (0.0, 1.75), (0.26, 0.32), Tone::Deep, LINE);
    for x in [-1.0, 1.0] {
        wall(p, (x - 0.19, 0.0), (0.38, 0.95), Tone::Snow, LINE);
        cone(p, (x, 0.95), (0.52, 0.78), Tone::Deep, LINE);
        panes(p, (x - 0.04, 0.58), 0.0, 1, (0.1, 0.2), Tone::Ink);
        panes(p, (x - 0.04, 0.18), 0.0, 1, (0.1, 0.2), Tone::Ink);
    }
    for y in [0.12, 0.44] {
        panes(p, (-0.68, y), 0.24, 2, (0.1, 0.2), Tone::Ink);
        panes(p, (0.44, y), 0.24, 2, (0.1, 0.2), Tone::Ink);
    }
    arch(p, (0.0, 0.0), (0.22, 0.38), Tone::Wood, FINE);
    panes(p, (-0.16, 0.6), 0.16, 3, (0.08, 0.24), Tone::Ink);
    for y in [0.38, 0.92] {
        line(p, &[(-0.3, y + 0.02), (0.3, y + 0.02)], FINE, Tone::Gold);
    }
}

// The palace of a sultan: a gate with two slim towers, domes over the halls.
pub(super) fn sultan(p: &mut Pen) {
    for (x, r) in [(-0.82, 0.24), (0.82, 0.24), (0.0, 0.42)] {
        wall(p, (x - r, 0.5), (r * 2.0, 0.42), Tone::Wall, LINE);
        dome(p, (x, 0.92), (r, r * 0.9), Tone::Iron, LINE);
        line(p, &[(x, 0.9 + r * 0.9), (x, 1.06 + r * 0.9)], 0.05, Tone::Gold);
    }
    wall(p, (-1.2, 0.0), (2.4, 0.62), Tone::Wall, LINE);
    for x in [-0.98, -0.72, 0.72, 0.98] {
        arch(p, (x, 0.0), (0.18, 0.42), Tone::Deep, FINE);
    }
    // Wide eaves over the walls.
    roof(p, (-0.85, 0.6), (0.84, 0.16), 0.75, Tone::DarkRock, LINE);
    roof(p, (0.85, 0.6), (0.84, 0.16), 0.75, Tone::DarkRock, LINE);
    wall(p, (-0.34, 0.0), (0.68, 0.84), Tone::Rock, LINE);
    teeth(p, (-0.34, 0.84), 0.68, 5, Tone::Rock, FINE);
    arch(p, (0.0, 0.0), (0.36, 0.56), Tone::Wood, LINE);
    line(p, &[(0.0, 0.0), (0.0, 0.52)], FINE, Tone::Ink);
    fill(p, &block((-0.2, 0.63), (0.4, 0.11)), Tone::DarkLeaf);
    for x in [-0.44, 0.44] {
        wall(p, (x - 0.11, 0.0), (0.22, 1.1), Tone::Rock, LINE);
        wall(p, (x - 0.15, 1.08), (0.3, 0.12), Tone::Rock, LINE);
        cone(p, (x, 1.2), (0.28, 0.58), Tone::Iron, LINE);
        arch(p, (x - 0.02, 0.72), (0.07, 0.18), Tone::Ink, 0.0);
    }
    for x in [-1.24, 1.24] {
        cypress(p, (x, -0.05), 0.95);
    }
    for (x, color) in [(-0.14, Tone::Roof), (0.16, Tone::Purple)] {
        person(p, (x, -0.1), 0.26, color);
    }
}

// A castle of Japan: roof over roof on a base of stone.
pub(super) fn japanese(p: &mut Pen) {
    let base = [(-1.0, 0.0), (1.0, 0.0), (0.84, 0.3), (0.78, 0.52), (-0.78, 0.52), (-0.84, 0.3)];
    solid(p, &base, 0.74, Tone::Rock, LINE);
    for way in [[(-0.9, 0.17), (-0.2, 0.15), (0.9, 0.18)], [(-0.8, 0.35), (0.1, 0.33), (0.8, 0.36)]] {
        line(p, &way, FINE, Tone::Ink);
    }
    for (x, y) in [
        (-0.6, 0.0),
        (-0.15, 0.0),
        (0.35, 0.0),
        (-0.4, 0.17),
        (0.1, 0.16),
        (0.6, 0.17),
        (-0.55, 0.35),
        (-0.1, 0.34),
        (0.4, 0.35),
    ] {
        line(p, &[(x, y), (x + 0.02, y + 0.16)], FINE, Tone::Ink);
    }
    for (i, (y, w)) in [(0.52, 1.36), (0.96, 1.04), (1.38, 0.72)].into_iter().enumerate() {
        wall(p, (-w / 2.0, y), (w, 0.32), Tone::Snow, LINE);
        fill(p, &block((-w / 2.0 + 0.02, y + 0.02), (w - 0.04, 0.08)), Tone::Coal);
        let count = 6 - i;
        panes(p, (-w * 0.38, y + 0.13), w * 0.76 / (count - 1) as f32, count, (0.08, 0.1), Tone::Ink);
        let tall = if i == 2 { 0.44 } else { 0.27 };
        eaves(p, (0.0, y + 0.25), (w * 1.44, tall), if i == 2 { 0.4 } else { 0.55 }, Tone::Iron, LINE);
    }
    for (y, w) in [(0.8, 0.5), (1.24, 0.36)] {
        cone(p, (0.0, y + 0.02), (w, 0.22), Tone::Iron, LINE);
        cone(p, (0.0, y + 0.03), (w * 0.5, 0.1), Tone::Snow, FINE);
    }
    for s in [-1.0, 1.0] {
        line(p, &soft(&[(s * 0.2, 2.06), (s * 0.27, 2.1), (s * 0.25, 2.2)]), 0.06, Tone::Gold);
    }
    // A cherry tree.
    line(p, &[(1.12, -0.02), (1.1, 0.25), (1.2, 0.45)], 0.07, Tone::Ink);
    puffs(p, &[(1.0, 0.42, 0.14), (1.27, 0.44, 0.15), (1.12, 0.57, 0.16)], Tone::Skin, FINE);
}

// An Indian palace of red stone with white domes, mirrored in its pool.
pub(super) fn indian(p: &mut Pen) {
    for x in [-0.36, 0.36] {
        wall(p, (x - 0.14, 0.7), (0.28, 0.3), Tone::Autumn, LINE);
        onion(p, (x, 1.0), (0.17, 0.36), Tone::Snow, LINE);
    }
    wall(p, (-0.26, 0.8), (0.52, 0.34), Tone::Autumn, LINE);
    onion(p, (0.0, 1.14), (0.36, 0.72), Tone::Snow, LINE);
    line(p, &[(0.0, 1.82), (0.0, 2.0)], 0.05, Tone::Gold);
    wall(p, (-0.9, 0.0), (1.8, 0.72), Tone::Autumn, LINE);
    line(p, &[(-0.88, 0.64), (0.88, 0.64)], 0.045, Tone::Snow);
    for x in [-0.66, -0.42, 0.42, 0.66] {
        for y in [0.04, 0.34] {
            arch(p, (x, y), (0.15, 0.24), Tone::Snow, 0.0);
            arch(p, (x, y), (0.1, 0.19), Tone::Ink, 0.0);
        }
    }
    wall(p, (-0.3, 0.0), (0.6, 0.9), Tone::Autumn, LINE);
    arch(p, (0.0, 0.0), (0.42, 0.74), Tone::Snow, FINE);
    arch(p, (0.0, 0.0), (0.25, 0.52), Tone::Ink, 0.0);
    for x in [-0.98, 0.98] {
        wall(p, (x - 0.15, 0.0), (0.3, 0.92), Tone::Autumn, LINE);
        form(p, &block((x - 0.2, 0.9), (0.4, 0.07)), Tone::Snow, FINE);
        for a in [-0.13, 0.0, 0.13] {
            line(p, &[(x + a, 0.97), (x + a, 1.16)], 0.05, Tone::Ink);
        }
        onion(p, (x, 1.15), (0.2, 0.36), Tone::Snow, LINE);
        arch(p, (x - 0.03, 0.45), (0.1, 0.24), Tone::Ink, 0.0);
    }
    wall(p, (-1.25, -0.1), (2.5, 0.12), Tone::Wall, LINE);
    form(p, &[(-0.28, -0.1), (0.28, -0.1), (0.5, -0.42), (-0.5, -0.42)], Tone::Sea, LINE);
    line(p, &[(-0.1, -0.2), (0.12, -0.2)], FINE, Tone::Foam);
    line(p, &[(-0.2, -0.32), (0.2, -0.32)], FINE, Tone::Foam);
    for x in [-0.95, -0.66, 0.66, 0.95] {
        cypress(p, (x, -0.4), 0.42);
    }
}

// A Roman villa: low roofs around a court, columns, vines and cypresses.
pub(super) fn villa(p: &mut Pen) {
    for (x, h) in [(-1.1, 1.15), (-0.88, 0.95), (1.08, 1.2)] {
        cypress(p, (x, 0.12), h);
    }
    wall(p, (0.34, 0.3), (0.42, 0.72), Tone::Wall, LINE);
    roof(p, (0.55, 1.02), (0.56, 0.2), 0.4, Tone::Autumn, LINE);
    arches(p, (0.46, 0.74), 0.17, 2, (0.09, 0.18), Tone::Ink);
    wall(p, (-0.7, 0.1), (1.4, 0.56), Tone::Wall, LINE);
    roof(p, (0.0, 0.64), (1.56, 0.28), 0.84, Tone::Autumn, LINE);
    for i in 0..9 {
        let x = -0.6 + i as f32 * 0.15;
        line(p, &[(x, 0.67), (x * 0.9, 0.89)], FINE, Tone::DarkEarth);
    }
    fill(p, &block((-0.56, 0.1), (1.12, 0.44)), Tone::Roof);
    panes(p, (0.0, 0.1), 0.0, 1, (0.2, 0.34), Tone::Ink);
    columns(p, (-0.62, 0.08), (1.24, 0.48), 6, Tone::Snow, FINE);
    for x in [-0.9, 0.9] {
        wall(p, (x - 0.3, 0.0), (0.6, 0.46), Tone::Wall, LINE);
        cone(p, (x, 0.44), (0.74, 0.25), Tone::Autumn, LINE);
        panes(p, (x - 0.12, 0.16), 0.22, 2, (0.09, 0.16), Tone::Ink);
    }
    wall(p, (-0.66, 0.0), (1.32, 0.09), Tone::Rock, FINE);
    form(p, &[(-0.38, -0.08), (0.38, -0.08), (0.5, -0.3), (-0.5, -0.3)], Tone::Sea, LINE);
    line(p, &[(-0.2, -0.19), (0.16, -0.19)], FINE, Tone::Foam);
    for x in [-0.72, 0.72] {
        form(
            p,
            &[(x - 0.07, -0.26), (x + 0.07, -0.26), (x + 0.1, -0.06), (x - 0.1, -0.06)],
            Tone::Roof,
            FINE,
        );
        puffs(p, &[(x - 0.07, 0.0, 0.08), (x + 0.07, 0.0, 0.08), (x, 0.07, 0.08)], Tone::Leaf, FINE);
    }
}

// A long palace with a fountain and clipped trees in its garden.
pub(super) fn garden(p: &mut Pen) {
    for (x, w, h) in [(0.0, 2.2, 0.62), (-0.95, 0.5, 0.74), (0.95, 0.5, 0.74), (0.0, 0.66, 0.78)] {
        wall(p, (x - w / 2.0, 0.4), (w, h), Tone::Sand, LINE);
        if w < 1.0 {
            roof(p, (x, 0.4 + h), (w * 1.08, 0.24), 0.78, Tone::Iron, LINE);
        }
        line(p, &[(x - w / 2.0, 0.4 + h * 0.52), (x + w / 2.0, 0.4 + h * 0.52)], FINE, Tone::Ink);
    }
    for i in 0..13 {
        let x = -1.08 + i as f32 * 0.18;
        if x.abs() > 0.05 {
            arch(p, (x, 0.44), (0.09, 0.22), Tone::Ink, 0.0);
        }
        panes(p, (x, 0.78), 0.0, 1, (0.08, 0.16), Tone::Ink);
    }
    cone(p, (0.0, 1.16), (0.5, 0.2), Tone::Snow, FINE);
    arch(p, (0.0, 0.4), (0.16, 0.3), Tone::Wood, FINE);
    form(p, &[(-1.15, 0.38), (1.15, 0.38), (1.38, -0.5), (-1.38, -0.5)], Tone::Meadow, LINE);
    fill(p, &[(-0.14, 0.36), (0.14, 0.36), (0.34, -0.48), (-0.34, -0.48)], Tone::Sand);
    for s in [-1.0, 1.0] {
        form(
            p,
            &[(s * 0.3, 0.28), (s * 0.98, 0.28), (s * 1.02, 0.12), (s * 0.34, 0.12)],
            Tone::DarkLeaf,
            FINE,
        );
        form(p, &[(s * 0.4, 0.23), (s * 0.9, 0.23), (s * 0.92, 0.17), (s * 0.42, 0.17)], Tone::Lava, 0.02);
        form(
            p,
            &[(s * 0.56, -0.16), (s * 1.16, -0.16), (s * 1.2, -0.38), (s * 0.62, -0.38)],
            Tone::DarkLeaf,
            FINE,
        );
        form(
            p,
            &[(s * 0.68, -0.22), (s * 1.06, -0.22), (s * 1.08, -0.31), (s * 0.7, -0.31)],
            Tone::Gold,
            0.02,
        );
        for (x, y) in [(0.46, 0.02), (1.14, 0.0), (0.5, -0.46), (1.28, -0.5)] {
            cone(p, (s * x, y), (0.2, 0.36), Tone::DarkLeaf, FINE);
        }
    }
    p.shape(&Pen::oval(on(0.0, -0.16), vec2(0.32, 0.14)), Tone::Wall, LINE);
    p.shape(&Pen::oval(on(0.0, -0.15), vec2(0.25, 0.09)), Tone::Sea, FINE);
    for (x, h) in [(0.09, 0.42), (0.19, 0.28)] {
        for s in [-1.0, 1.0] {
            line(
                p,
                &soft(&[(0.0, -0.14), (s * x * 0.3, h), (s * x * 0.75, h * 0.9), (s * x, -0.12)]),
                0.04,
                Tone::Deep,
            );
        }
    }
}
