pub fn stars(n: u32) -> String {
    "*".repeat((1usize << n) as usize)
}