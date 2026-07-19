# playground

## Структура

```
.
├── rust-toolchain.toml   # зафиксированная версия компилятора (1.97.0)
├── Cargo.toml
├── src/
│   ├── main.rs           # тонкая точка входа
│   └── lib.rs            # вся логика — сюда добавляются pub mod по мере роста
├── tests/                # интеграционные тесты (видят только public API)
├── benches/              # бенчмарки на criterion (cargo bench)
├── examples/             # cargo run --example <name>
├── .devcontainer/        # окружение для VSCode Dev Containers
└── .vscode/launch.json   # отладка через CodeLLDB
```

## Команды

```bash
cargo run                      # собрать и запустить main.rs
cargo test                     # юнит- + интеграционные тесты
cargo bench                    # бенчмарки
cargo run --example example    # запустить example
cargo clippy -- -W clippy::pedantic
cargo fmt
```

## Добавление модуля

1. Создать `src/имя_модуля.rs`
2. Добавить `pub mod имя_модуля;` в `src/lib.rs`
3. Юнит-тесты — прямо в файле модуля в `#[cfg(test)] mod tests { ... }`
