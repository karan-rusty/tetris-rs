pub const WIDTH: usize = 10;
pub const HEIGHT: usize = 20;
pub fn collides(board: &[[u8; WIDTH]; HEIGHT], shape: &[(i32, i32); 4], px: i32, py: i32) -> bool {
    for &(dx, dy) in shape {
        let x = px + dx;
        let y = py + dy;
        if x < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return true;
        }
        if y >= 0 && board[y as usize][x as usize] != 0 {
            return true;
        }
    }
    false
}
