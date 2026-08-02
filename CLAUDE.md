# Проект: Foggy Cloud — децентрализованные фото-видео альбомы (P2P)

## Что строим
Десктоп-приложение: каждый пользователь — это нода в приватной P2P-сети замкнутой
группы (друзья/выпускники). Ноды хранят фото/видео локально и делятся альбомами.
Цель UX: «скачал → установил → отсканировал QR → пользуешься». Лёгкий фоновый процесс.

## Стек (строго)
- Оболочка: Tauri v2 (Rust backend + webview UI)
- Frontend: React + TypeScript + Vite (галерея, минимализм)
- P2P: rust-libp2p (QUIC + TCP )
- Индекс: SQLite (через sqlx или rusqlite)
- Криптография: ed25519-dalek (ключи/подписи), возможно age/chacha для шифрования файлов
- QR: генерация и парсинг (qrcode + декодер)
- Async runtime: tokio

## Ограничения
- Итоговый установщик компактный (цель < 15 МБ), фоновое потребление RAM минимальное.
- Никаких тяжёлых зависимостей без необходимости. Один бинарник.
- Кроссплатформенность: Windows, macOS, Linux.

## Архитектура (модули Rust)
1. `identity`   — Ed25519 ключи ноды, PeerID, безопасное хранение ключей.
2. `network`    — обёртка над libp2p Swarm: транспорты, gossipsub, relay, DCUtR, mDNS.
                  Лесенка связности: direct → relay-пул → (ZeroTier позже) → запомнить рабочий путь.
3. `group`      — создание/вступление в группу, QR payload (см. ниже), invite-токены, revocation.
4. `index`      — CRDT-индекс альбомов/файлов поверх SQLite; распространение через gossipsub.
5. `blocks`     — файл = блоки с хэшами; multi-source загрузка (Bitswap-подобная); пиннинг; кэш.
6. `media`      — генерация миниатюр (фото/видео), faststart-проверка MP4, локальный
                  HTTP-сервер на 127.0.0.1 для отдачи видео плееру через Range-запросы.
7. `limits`     — лимиты места/трафика/CPU.
8. `commands`   — Tauri commands (мост между UI и ядром).

## QR payload (JSON, компактно)
{
  "v": 1,
  "group_id": "...",
  "group_pubkey": "ed25519:BASE64",
  "invite_token": "signed, TTL",
  "bootstrap": ["host:port", "..."],
  "zerotier": { "network_id": "..." },
  "inviter_pubkey": "ed25519:..."
}
Всё критичное проверяется подписью group_pubkey. Если payload не влезает в QR —
класть минимум (group_id, group_pubkey, один bootstrap, invite_token), остальное нода
подтянет по сети с проверкой подписи.

## Модель данных (индекс)
- Album { id, name, owner_pubkey, created_at, cover_thumb }
- File  { id, album_id, name, size, blake3_hash, mime, author_pubkey, read_only, faststart }
- Copy  { file_id, node_peer_id, has_blocks, last_seen }
- Node  { peer_id, pubkey, display_name, last_seen }
- Relay { addr, owner, priority, signature }  // подписан ключом группы
Миниатюры реплицируются на все ноды всегда (мгновенная галерея).
Оригиналы — по требованию / по пину.

## UI (экраны)
- Onboarding: создать группу | вступить (скан QR / загрузка картинки QR).
- Галерея альбомов (сетка превью) + поиск.
- Просмотр альбома: фото-вьюер, встроенный видеоплеер (src = http://127.0.0.1:PORT/file/{id}),
  слайдшоу, drag-and-drop добавления.
- На файле: Смотреть | Сохранить копию | индикатор «локально / N копий / недоступно».
- Настройки: лимиты, статус сети, список relay, участники, трей (фон/пауза/выход).

## Структура проекта

### Файловая организация для Claude
```
foggy_cloud/
├─ CLAUDE.md                  ← Ты здесь (инструкции проекта)
├─ Cargo.toml                 ← Rust deps (ed25519-dalek, tokio, tauri, serde, qrcode)
├─ build.rs                   ← Tauri build script
├─ package.json               ← npm deps (react, typescript, vite, @tauri-apps/api)
├─ vite.config.ts             ← Vite + Tauri config
│
├─ src/                       ← BACKEND (Rust)
│  ├─ main.rs                 ← Entry point, Tauri setup, command handlers registration
│  ├─ commands.rs             ← Tauri RPC handlers (create_group, join_group, get_albums)
│  │                           └─ Структура: CommandResponse<T>, GroupInfo, Request/Response types
│  ├─ identity.rs             ← Identity module (Ed25519 keys, PeerID via libp2p)
│  │                           └─ pub struct Identity { peer_id, display_name, signing_key }
│  ├─ group.rs                ← Group module (QR payload, invite tokens, group creation)
│  │                           └─ pub struct Group { id, created_at, group_pubkey... }
│  ├─ logger.rs               ← Log initialization (env_logger)
│  │
│  └─ frontend/               ← FRONTEND (React + TypeScript)
│     ├─ main.tsx             ← React DOM entry (ReactDOM.createRoot)
│     ├─ App.tsx              ← Main component: state (groupInfo, currentScreen, joinGroupId...)
│     │                        └─ Два экрана: 'onboarding' (create/join group), 'gallery' (albums)
│     └─ App.css              ← Стили (button, modal, form, grid)
│
├─ src-tauri/                 ← Tauri generated config
│  └─ tauri.conf.json         ← Window size, permissions, bundle settings
│
├─ logs/
│  └─ foggy_cloud.log         ← Runtime logs (readonly для отладки)
│
├─ .gitignore                 ← peer_identity.json (temp storage), logs/
└─ peer_identity.json         ← Temp: {peer_id, group_id} (будет SQLite на этапе 4)
```

### Быстрая навигация
| Что изменить | Файл |
|---|---|
| Добавить новый Tauri command | src/commands.rs |
| Добавить логику identity/группы | src/identity.rs или src/group.rs |
| Изменить UI экран | src/frontend/App.tsx |
| Изменить стили | src/frontend/App.css |
| Добавить новый npm пакет | package.json + npm install в src/frontend |
| Добавить Rust дependency | Cargo.toml + cargo build |

### Ключевые структуры данных
- **GroupInfo** (commands.rs): { group_id, group_name, peer_id, display_name, pubkey, created_at }
- **Identity** (identity.rs): { peer_id, display_name, signing_key }
- **Group** (group.rs): { id, display_name, group_pubkey, inviter_pubkey, created_at, group_signing_key }

## Порядок реализации (делай поэтапно, после каждого этапа — сборка и краткий отчёт)
Этап 1: Скелет Tauri v2 + React, трей, пустая галерея, Tauri commands-заглушки.
Этап 2: identity + group + генерация/скан QR + создание/вступление в группу локально.
Этап 3: network — два узла находят друг друга (mDNS в локалке), gossipsub-обмен «привет».
Этап 4: index (SQLite + CRDT) + распространение метаданных альбома через gossipsub.
Этап 5: blocks — добавление файла, хэширование (blake3), обмен блоками между двумя нодами.
Этап 6: media — миниатюры + локальный HTTP-сервер для видео (Range) + плеер в UI.
Этап 7: relay (Circuit Relay v2) + DCUtR для работы за NAT; лесенка приоритетов.
Этап 8: limits + пиннинг + индикаторы доступности + полировка UI.
ZeroTier-fallback — оставить TODO-заглушками (не реализовывать в MVP).

## Требования к коду
- Идиоматичный Rust, ошибки через Result + thiserror/anyhow, async на tokio.
- Комментарии — только к неочевидным местам (P2P, CRDT-слияние).
- Разбей на crate-модули как выше; UI-мост через Tauri commands + события (emit) для прогресса.
- README с инструкцией сборки под 3 ОС и командами запуска двух локальных нод для теста.
- Не тащи лишних зависимостей; обоснуй каждую крупную.

## Начни с Этапа 1 и покажи структуру проекта + Cargo.toml + package.json,
затем жди подтверждения перед Этапом 2.

Используй простую структуру проекта.
Разделяй исходники на модули по логике. 

Создавай отдельные методы/функции только если код внутри них длиннее 10-12 строк или если функция будет переиспользоваться в коде более 2 раз (тогда ограничений по количеству строк нет).
 
для cargo используем MinGW-w64

python3 не работает. используй команду py

## Хранение данных
**Временно на этапе 2-3**: peer_id и group_id хранятся в локальном файле (`peer_identity.json` в app data directory).
Позже нужно переделать на надёжное хранилище (SQLite или encrypted keystore).