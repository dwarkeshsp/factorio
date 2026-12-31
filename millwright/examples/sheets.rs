//! Lays the game's pictures out on PNG sheets for the browser version, with a list of where each one is.
//!     cargo run --release --example sheets -- DIR
use millwright::pack::{all, paeth, unpng, Place};
const SIDE: usize = 2048;

fn png(w: usize, h: usize, ch: usize, px: &[u8]) -> Vec<u8> {
    let row = w * ch;
    let mut raw = Vec::with_capacity((row + 1) * h);
    for y in 0..h {
        raw.push(4);
        for i in 0..row {
            let at = |dx: usize, dy: usize| if i >= dx * ch && y >= dy { px[(y - dy) * row + i - dx * ch] } else { 0 };
            raw.push(px[y * row + i].wrapping_sub(paeth(at(1, 0), at(0, 1), at(1, 1))));
        }
    }
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xEDB88320 ^ c >> 1 } else { c >> 1 })).collect();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], d: &[u8]| {
        out.extend((d.len() as u32).to_be_bytes()); out.extend(kind); out.extend(d);
        out.extend((!kind.iter().chain(d).fold(!0u32, |c, b| table[((c ^ *b as u32) & 255) as usize] ^ c >> 8)).to_be_bytes());
    };
    let mut head = vec![]; head.extend((w as u32).to_be_bytes()); head.extend((h as u32).to_be_bytes()); head.extend([8, if ch == 4 { 6 } else { 0 }, 0, 0, 0]);
    chunk(b"IHDR", &head); chunk(b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9)); chunk(b"IEND", &[]);
    out
}

fn main() {
    let dir = std::env::args().nth(1).expect("a folder to write to");
    let list = all();
    let mut place: Vec<Place> = list.iter().map(|p| (p.0.clone(), [0; 7], [0; 7])).collect();
    let mut sheets: Vec<(usize, usize, Vec<u8>)> = vec![];
    for ch in [4, 1] {
        let of = |i: usize| if ch == 4 { (&list[i].1, &list[i].2) } else { (&list[i].3, &list[i].4) };
        // Rows of pictures, the tallest first.
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by_key(|i| (-of(*i).0[1], -of(*i).0[0], *i));
        let (mut x, mut y, mut tall) = (SIDE, SIDE, 0);
        for i in order {
            let (r, px) = of(i);
            let (w, h) = (r[0] as usize, r[1] as usize);
            if x + w > SIDE { x = 0; y += tall; tall = h; }
            if y + h > SIDE { sheets.push((ch, 0, vec![0; SIDE * SIDE * ch])); x = 0; y = 0; tall = h; }
            let n = sheets.len() - 1;
            let s = &mut sheets[n];
            for k in 0..w * h { for c in 0..ch { s.2[((y + k / w) * SIDE + x + k % w) * ch + c] = px[c][k]; } }
            s.1 = s.1.max(y + h);
            let at = [n as i32, x as i32, y as i32, r[0], r[1], r[2], r[3]];
            if ch == 4 { place[i].1 = at; } else { place[i].2 = at; }
            x += w;
        }
    }
    let done: Vec<Vec<u8>> = std::thread::scope(|s| { let t: Vec<_> = sheets.iter().map(|(ch, h, px)| s.spawn(move || png(SIDE, *h, *ch, &px[..SIDE * h * ch]))).collect(); t.into_iter().map(|t| t.join().unwrap()).collect() });
    for (i, f) in done.iter().enumerate() {
        assert!(unpng(f).unwrap().px == sheets[i].2[..SIDE * sheets[i].1 * sheets[i].0]);
        std::fs::write(format!("{dir}/sheet-{i}.png"), f).unwrap();
        println!("sheet-{i}.png {} bytes", f.len());
    }
    let rows: Vec<String> = place.iter().map(|p| serde_json::to_string(p).unwrap()).collect();
    std::fs::write(format!("{dir}/pictures.json"), format!("[\n{}\n]\n", rows.join(",\n"))).unwrap();
}
