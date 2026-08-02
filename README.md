# Foggy Cloud v0.1.4 — Децентрализованные фото-видео альбомы (P2P)

Десктоп-приложение для создания приватной P2P-сети замкнутой группы (друзья/выпускники), где ноды хранят фото/видео локально и делятся альбомами.

## Требования

- **Rust** 1.70+ (установить с https://rustup.rs/)
  - Windows: используем `stable-x86_64-pc-windows-gnu` + MinGW-w64 toolchain
- **Node.js** 18+ (npm или yarn)
- **Windows 10/11**, **macOS**, или **Linux**
- Для Windows: MinGW-w64 с `windres` (для компиляции ресурсов)

## Сборка

### 1. Установить зависимости

```bash
npm install

# Один раз установить tauri-cli (глобально)
cargo install tauri-cli --locked
```

### 2. Запустить в режиме разработки

```bash
cargo tauri dev
```

Это автоматически:
- Запустит Vite dev-сервер на http://localhost:5173
- Откроет приложение Tauri с горячей перезагрузкой

### 3. Собрать для продакшена

```bash
cargo tauri build
```

Инсталлер будет в `target/release/bundle/`

**Оптимизация размера (release сборка):**
- Debug: ~230 МБ (с символами)
- Release: ~40-60 МБ (stripped, LTO)

## Структура проекта

```
foggy_cloud/
├── src/
│   ├── main.rs              # Tauri app entry point + logger init
│   ├── commands.rs          # Tauri commands (create_group, join_group, generate_qr)
│   ├── identity.rs          # Ed25519 key management, PeerID
│   ├── group.rs             # Group creation/joining, QR payload, QR generation
│   ├── logger.rs            # File logging (./logs/foggy_cloud.log)
│   └── frontend/
│       ├── main.tsx         # React entry point
│       ├── App.tsx          # Main React with Debug console
│       └── App.css          # Styling + Debug panel
├── logs/                    # Application logs (auto-created)
├── Cargo.toml              # Rust dependencies
├── package.json            # Node dependencies
├── tauri.conf.json         # Tauri config
├── tsconfig.json           # TypeScript config
├── vite.config.ts          # Vite config
├── TESTING_STAGE2.md       # Testing guide
└── index.html              # HTML template
```

## Stage 1 — Skeleton ✅
- Tauri v2 skeleton
- React + TypeScript + Vite
- Tray integration (toggle show/hide + quit)
- Empty gallery UI with onboarding stubs

## Stage 2 — Identity & Group ✅
- `identity` module — Ed25519 ключи, PeerID, подписи
- `group` module — создание/вступление в группу, invite tokens
- QR генерация (PNG) и парсинг
- Tauri commands: `create_group`, `join_group`, `generate_qr`, `get_group_info`
- Frontend Debug console для тестирования
- File logging с временем в `./logs/foggy_cloud.log`

### Командная строка для тестирования Stage 2
```bash
# Dev режим с автоперезагрузкой
npm run tauri dev

# Запуск тестов Stage 2
# см. TESTING_STAGE2.md
```

## Next: Stage 3
- Network: mDNS peer discovery
- libp2p Swarm + gossipsub
- Multi-node testing (2 локальных ноды)
