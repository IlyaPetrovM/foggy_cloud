# Foggy Cloud — Децентрализованные фото-видео альбомы (P2P)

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
```

### 2. Запустить в режиме разработки
```bash
npm run tauri dev
```
Откроет приложение Tauri и dev-сервер Vite на http://localhost:5173.

### 3. Собрать для продакшена
```bash
npm run tauri build
```
Инсталлер будет в `src-tauri/target/release/bundle/`.

## Структура проекта

```
foggy-cloud/
├── src/
│   ├── main.rs              # Tauri app entry point
│   ├── commands.rs          # Tauri commands
│   └── frontend/
│       ├── main.tsx         # React entry point
│       ├── App.tsx          # Main React component
│       └── App.css          # Styling
├── Cargo.toml              # Rust dependencies
├── package.json            # Node dependencies
├── tauri.conf.json         # Tauri config
├── tsconfig.json           # TypeScript config
├── vite.config.ts          # Vite config
└── index.html              # HTML template
```

## Stage 1 — Skeleton ✅
- Tauri v2 skeleton
- React + TypeScript + Vite
- Tray integration (toggle show/hide + quit)
- Empty gallery UI with onboarding stubs

## Next: Stage 2
- `identity` module — Ed25519 ключи, PeerID
- `group` module — создание/вступление в группу
- QR генерация и парсинг
- Локальное управление группой
