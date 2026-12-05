use std::{cmp, io};

fn main() {
    let mut rows: Vec<Vec<u8>> = Vec::new();

    let mut buf = String::new();
    while let Ok(n) = io::stdin().read_line(&mut buf)
        && n > 0
    {
        let row: Vec<u8> = buf
            .trim()
            .chars()
            .map(|c| match c {
                '#' => 1,
                '.' => 0,
                _ => panic!("Unexpected character {c}"),
            })
            .collect();
        rows.push(row);
        buf.clear();
    }

    let mut total = 0;
    let mut total_rotated = 0;
    let grid_size = cmp::min(rows.len(), rows[0].len());
    for size in 2..=grid_size {
        total += num_squares_of_size(&rows, size);
        total_rotated += num_rotated_squares_of_size(&rows, size);
    }

    println!("The map contains {total} squares.");
    println!("The map contains {total_rotated} (rotated) squares.");
}

fn num_squares_of_size(rows: &Vec<Vec<u8>>, size: usize) -> u32 {
    let mut offset_x = 0;
    let mut offset_y = 0;

    let mut num_squares = 0;

    while size + offset_x <= rows[0].len() {
        while size + offset_y <= rows.len() {
            if rows[offset_y][offset_x] == 0 {
                offset_y += 1;
                continue;
            }
            let count = rows[offset_y][offset_x]
                + rows[offset_y + size - 1][offset_x]
                + rows[offset_y][offset_x + size - 1]
                + rows[offset_y + size - 1][offset_x + size - 1];
            if count == 4 {
                num_squares += 1
            }
            offset_y += 1;
        }
        offset_y = 0;
        offset_x += 1;
    }

    num_squares
}

fn num_rotated_squares_of_size(rows: &Vec<Vec<u8>>, size: usize) -> u32 {
    let mut offset_x = 0usize;
    let mut offset_y = 0usize;

    let mut num_rotated_squares = 0;

    while offset_x < rows[0].len() {
        while size + offset_y <= rows.len() {
            if rows[offset_y][offset_x] == 0 {
                offset_y += 1;
                continue;
            }
            let edges = find_all_edges(
                Point(offset_x, offset_y),
                Point(rows[0].len(), rows.len()),
                size,
            );
            for edge in edges {
                let Point(x0, y0) = edge.0;
                let Point(x1, y1) = edge.1;
                let Point(x2, y2) = edge.2;
                let Point(x3, y3) = edge.3;

                let count = rows[y0][x0] + rows[y1][x1] + rows[y2][x2] + rows[y3][x3];
                if count == 4 {
                    num_rotated_squares += 1
                }
            }
            offset_y += 1;
        }
        offset_y = 0;
        offset_x += 1
    }
    num_rotated_squares
}

#[derive(Debug)]
struct Point(usize, usize);

fn find_all_edges(point: Point, bounds: Point, size: usize) -> Vec<(Point, Point, Point, Point)> {
    let Point(x, y) = point;
    let Point(x_max, _) = bounds;

    let mut edges: Vec<(Point, Point, Point, Point)> = Vec::new();
    for d in 0..(size - 1) {
        if x < d || x + size - 1 - d >= x_max {
            continue;
        }
        let p0 = Point(x, y);
        let p1 = Point(x + size - 1 - d, y + d);
        let p2 = Point(x + size - 1 - 2 * d, y + size - 1);
        let p3 = Point(x - d, y + size - 1 - d);

        edges.push((p0, p1, p2, p3));
    }

    edges
}
