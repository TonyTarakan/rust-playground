// Файлы в examples/ компилируются как отдельные бинарники, использующие библиотеку как внешний крейт.
// Запуск: cargo run --example example
use playground::add;

fn main() {
    println!("2 + 2 = {}", add(2, 2));
}
