pub fn points(cleared: usize, level: usize) -> usize {
    let base = match cleared {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    base * level
}
