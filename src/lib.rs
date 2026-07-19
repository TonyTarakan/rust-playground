//! Библиотечная часть — сюда основная логика, main.rs остаётся тонким.

pub mod cache;
// pub mod ffi;
#[must_use]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Юнит-тесты живут прямо рядом с кодом, который тестируют —
// в отличие от C++, где обычно отдельная директория tests/ на всё.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_adds() {
        assert_eq!(add(2, 2), 4);
    }
}
