<div align="center">

<img src="assets/logo.png" alt="Логотип Vim++" width="220" />

# Vim++

**Мілiсекундний модальний редактор.** Rust + ratatui, нативні Lua-плагіни, тема Nordic.

[![Rust](https://img.shields.io/badge/rust-1.78%2B-%23b6ff3b?style=flat-square)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-%23b6ff3b?style=flat-square)](LICENSE)
[![Startup](https://img.shields.io/badge/запуск-%3C%2015%20мс-%23b6ff3b?style=flat-square)](#швидкість-запуску)

*English version: [README.md](README.md)*

</div>

---

## Чому Vim++

Vim++ стартує за **однозначні мілісекунди** — весь редактор це один бінарник Rust; немає окремого процесу плагінного хоста, немає рукостискання з демоном, немає довгоного автозавантаження. Коли ти запускаєш `vimpp src/main.rs`, ти вже редагуєш тоді, коли Vim щойно закінчив читати свої runtime-скрипти.

При цьому ти не втрачаєш нічого з Neovim-воркфлоу: **модальне редагування, таби, `:`-команди і плагіни — скриптуються нативно в Lua всередині процесу редактора** (через [mlua](https://crates.io/crates/mlua)). Жодного RPC, жодного мосту, жодного лагу.

| | Vim++ | Vim | Neovim |
|---|---|---|---|
| Запуск | **~5–15 мс** | 30–150 мс | 40–300 мс |
| Скриптинг | Lua, в межах процесу | Vimscript | Lua через RPC |
| UI | ratatui (скрізь, без GPU) | curses | curses |
| Пам'ять у покої | ~10 МБ | ~10 МБ | ~30 МБ |

## Можливості

- **Модальне ядро** — Normal / Insert / Visual (символьний і рядковий) / Command, з `hjkl w b e 0 $ ^ G gg`, `x dd dw yy p P i a A o O I`, `J` (склейка рядків), `u` / `<C-r>` (undo на 300 кроків), `/пошук` + `n` / `N`.
- **Нумерація рядків** — за замовчуванням показуються звичайні номери; `:set relativenumber` перемикає інші рядки на відстань від курсора.
- **Таби → буфери**, `gt` / `gT`, `<C-n>` / `<C-p>`, `:b[!]`, `:bd`, `:bn`, `:bp`, `:e файл`.
- **Файловий оглядач** — `Ctrl-b` відкриває/фокусує; `j/k` навігація, `Enter`/`l` відкриває файли і провалюється в теки, `h` піднімається.
- **Підсвітка синтаксису** — вбудований лексер без зовнішніх залежностей: Rust, JS/TS, Python, C/C++/C#, Go, Java, PHP, Lua, HTML, CSS, JSON, TOML, Markdown, SQL, YAML, Shell. Зміщення токенів рахуються в символах Unicode.
- **Автодоповнення слів** у Insert — попап зі слів буфера, `<Tab>` приймає, `<C-n>`/`<C-p>` гортає.
- **Попап доповнення команд** — `:set <Tab>` гортає `number`, `relativenumber`, `tabstop`, ...
- **Теми** — Nordic, Tokyo Night, Catppuccin, Gruvbox, One Dark, Dracula і Solarized Dark. `Shift-T` перемикає палітри, `:colorscheme назва` обирає тему; вибір зберігається в `~/.vimplus/config.toml`.
- **Створення файлів і тек** — `Ctrl-M` відкриває діалог; введи шлях із розширенням, наприклад `src/main.rs`, або натисни `Tab`, щоб створити теку.
- **Довідка** — натисніть `[ HELP ]`, клавішу `F1` або введіть `:help`, щоб переглянути повний опис функцій і клавіш.
- **Нативні Lua-плагіни** — див. нижче.

## Швидкість запуску

`vimpp` міряє час від `main()` до першого кадру і показує його при виході:

```
⚡ Vim++ готовий — старт за 6.1 мс. NamASTE ✌
```

Немає плагінів на диску = немає плати за плагіни. Lua вендориться в бінарник; `Lua::new()` коштує мікросекунди.

## Встановлення

**Однією командою з останнього релізу** (Linux x86_64):

```sh
curl -fsSL https://raw.githubusercontent.com/neofetch-tech/vimpp/main/scripts/install-linux.sh | sh
```

**Windows PowerShell**:

```powershell
irm https://raw.githubusercontent.com/neofetch-tech/vimpp/main/scripts/install-windows.ps1 | iex
```

**macOS (Apple Silicon і Intel)**:

```sh
curl -fsSL https://raw.githubusercontent.com/neofetch-tech/vimpp/main/scripts/install-macos.sh | sh
```

Інсталятор додає `vimpp` у користувацький `PATH`. Відкрий новий термінал, після чого запускай `vimpp`, `vimpp .` або `vimpp шлях/до/файлу`.

```sh
# збірка з джерел (Rust 1.78+)
git clone https://github.com/neofetch-tech/vimpp && cd vimpp
cargo build --release
./target/release/vimpp src/main.rs
```

На Windows: `cargo build --release`, потім `target\release\vimpp.exe src\main.rs`.

### Ручне створення файлів релізу

На Linux виконай `sh scripts/package-linux.sh`, на macOS — `sh scripts/package-macos.sh`, а у Windows PowerShell — `./scripts/build-windows.ps1`. Скрипти створять версійні файли у `dist/`; назва містить версію з `Cargo.toml` і платформу.

Щоб запускати програму командою `vimpp` з будь-якої теки, у корені проєкту виконай:

```sh
cargo install --path . --locked
vimpp src/main.rs
```

Cargo встановлює команду в `~/.cargo/bin` (Windows: `%USERPROFILE%\.cargo\bin`). Якщо термінал не знаходить `vimpp`, додай цю теку до `PATH` і відкрий термінал знову.

## Клавіші (шпаргалка v0.4)

| Режим | Клавіші |
|---|---|
| Увійти в режими | `i`, `I`, `a`, `A`, `o`, `O`, `v`, `V`, `:`, `/` |
| Рухатися | `h j k l`, `w b e`, `0 $ ^`, `gg G`, стрілки |
| Редагувати | `x dd dw`, `y p P`, `J` (склеїти), `u <C-r>` |
| Visual | `v`/`V`, `d`, `y`, `c`, тип виділення міняється `v`/`V` |
| Пошук | `/текст⏎`, далі `n` / `N` |
| Буфери | `gt`, `gT`, `<C-n>`, `<C-p>`, `:bn`, `:bp`, `:b 2`, `:bd!` |
| Файли | `<C-b>` (оглядач), `<C-m>` (створити), `:e шлях`, `:w [файл]`, `:wq`, `:x` |
| Теми | `Shift-T` перемикає 7 тем; `:colorscheme nordic|tokyonight|catppuccin|gruvbox|one-dark|dracula|solarized` |
| Старт і теки | Меню клавіш показується при кожному запуску; `Ctrl-K`, потім `O` — ввести шлях теки |
| Опції | `:set number`, `:set nonumber`, `:set tabstop=2`, `:set expandtab!` |
| Доповнення | `<Tab>`, `<C-n>`, `<C-p>` (у Insert); `<Tab>` у рядку `:` |

## Нативні Lua-плагіни

Все, що ти щодня скриптуєш у Neovim, працює **в межах одного процесу**:

```lua
-- ~/.vimplus/init.lua
vimpp.echo("мій конфіг вантажиться…")

vimpp.keymap.set("n", "Y", "y$")            -- рядок = годівля клавіш
vimpp.keymap.set("n", "<C-t>", function()   -- функція = повертає дію
  return ":set nu!"                          -- ":команда" — виконати ex-команду
end)

vimpp.command("Greet", function(args)       -- своя власна ex-команда
  return "!Привіт, " .. (args or "світе")   -- "!текст" = повідомлення
end)

vim.cmd(":set relativenumber")              -> застосується після init.lua
vimpp.set_option("tabstop", 2)
```

**Протокол дій**: хендлер повертає `":ex-команду"`, `!"повідомлення"` або сиру
послідовність ключів (`"gg"`, `"iHello"`, `"<Esc>"`...). `nil` = "оброблено,
без дій". увага-помент: `vimpp.echo/set_option/exec` і `vim.cmd` у час завантаження
**буферизуються** і застосовуються одразу після повернення зі скрипта — плагіни
компонуються без реентрантного пекла. `vim.api.nvim_set_keymap`, `vim.o`, `vim.g`
зашимлені для знайомості.

Налаштування живуть у двох щасливих місцях:

```
~/.vimplus/config.toml   # сторона Rust: кольори теми, number/tabstop/expandtab
~/.vimplus/init.lua      # сторона Lua: мапи, команди, твої найсміливіші ідеї
```

## Архітектура

```
src/
├── main.rs              # таймер старту, цикл подій (poll 120 мс, без бурі пробуджень)
├── buffer.rs            # rope (Ropey) + модель курсора + undo/redo + тести
├── app.rs               # режими, диспетчер, регістри, доповнення, виділення
├── command.rs           # ex-команди + кандидати для попапа ':'
├── keys.rs              # нотація Neovim (<C-s>) + RHS → синтезовані події
├── config.rs            # міні-TOML для теми/опцій
├── lua.rs               # Lua-хост (вендорена Lua 5.1, один процес)
├── explorer.rs          # файлове дерево в сайдбарі
├── highlight.rs         # юнікод-безпечний лексер, 18 мов
├── theme.rs             # сім палітр + перевизначення
├── ui.rs                # рендер ratatui, таби, попапи, статус-рядок
└── vimplus_bootstrap.lua # API `vimpp`, доступне юзер-скриптам
```

Правила дизайну: **нуль аллокацій у шляхові рендера**, **нуль блокуючого I/O на клавішах**,
**нуль плагінних процесів** — три речі, які роблять редактори повільними.

## Дорожня карта

- [ ] 0.2 — спліти (`:vsplit`), marks, текстові об'єкти типу `>{`, перегляд регістрів
- [ ] 0.3 — шар tree-sitter поверх наявного рендерера токенів
- [ ] 0.4 — LSP-клієнт у процесі, швидкий пошук (`:find`), кеш рядків
  без розділювачів для буферів на 1 мільйон рядків (rope вже готова)

## Спробувати редактор

Встановіть Rust і системний C-компілятор, потрібний для вбудованої Lua, потім запустіть:

```sh
cargo run -- src/main.rs
```

Натисніть `F1` або клацніть `[ HELP ]`, щоб побачити всі команди. Для швидкої перевірки: `Ctrl-B` відкриває дерево проєкту, `Enter` відкриває файл, `i` вмикає редагування, `Esc` повертає в Normal, `:w` зберігає. Спробуйте `/fn main`, `n` для пошуку та `:q` для виходу.

## Збірки GitHub і релізи

`.github/workflows/build.yml` збирає програми для Linux, macOS (Apple Silicon та Intel) і Windows після кожного push. Щоб створити GitHub Release `0.4.0` з файлами для завантаження, виконай:

```sh
git add -A
git commit -m "Release Vim++ 0.4.0"
git tag v0.4.0
git push origin main
git push origin v0.4.0
```

Workflow створить GitHub Release з інсталяційними файлами для Linux, macOS і Windows. Журнали збірки доступні у вкладці **Actions**.

## Ліцензія

MIT — див. [LICENSE](LICENSE). NamASTE ✌
