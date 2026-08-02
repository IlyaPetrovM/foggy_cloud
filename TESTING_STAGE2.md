# Stage 2 Testing Guide

## Quick Start

### 1. Build and Run Dev Server

```bash
# Terminal 1: Start Tauri dev server
npm run tauri dev
```

This will:
- Start the Vite dev server on `http://localhost:5173`
- Launch Tauri app window
- Initialize logger at `./logs/foggy_cloud.log`

### 2. Test UI Screens

The app has 3 main screens accessible via top navigation:

- **Onboarding**: Create group or join group (QR)
- **Gallery**: View group info and albums
- **Debug**: Interactive testing console with detailed logs

### 3. Debug Console Features

Click `Debug` tab to access the testing panel with:

#### Buttons
- **Create Group** → Creates new identity + group with signing key
- **Join Group** → Joins group using sample QR payload
- **Generate QR** → Generates QR code PNG (displays as image)
- **Get Group Info** → Fetches current group information
- **Clear Logs** → Clears the log display

#### Output Panels
- **QR Code Image**: Shows generated PNG with data
- **Group Info**: JSON dump of current group state
- **Logs Container**: Real-time command logs with timestamps

### 4. Log Files

Frontend logs are displayed in the Debug panel.

Backend logs are written to: `./logs/foggy_cloud.log`

Check this file to see:
- Startup sequence
- Command invocations with parameters
- Error messages
- QR generation details

## Testing Workflow

### Test 1: Create Group
1. Open **Debug** tab
2. Click **Create Group**
3. Check logs: Should see ✓ confirmation
4. Switch to **Gallery** tab → Should display group info
5. Check `./logs/foggy_cloud.log`:
   ```
   [timestamp] INFO: create_group() called | group_name: 'Test Group', display_name: 'Test User'
   [timestamp] INFO: Group created successfully: Test Group (peer_id: ...)
   ```

### Test 2: Generate QR
1. First create a group (Test 1)
2. In **Debug** tab, click **Generate QR**
3. Should see QR image and log: ✓ QR code generated (XXXXkB)
4. Check backend logs for token generation

### Test 3: Join Group
1. Click **Join Group**
2. Should see logs for QR parsing
3. Should switch to **Gallery** with new peer_id
4. Check logs:
   ```
   [timestamp] INFO: join_group() called
   [timestamp] INFO: Joined group ... as peer ...
   ```

### Test 4: Get Group Info
1. After creating/joining group
2. Click **Get Group Info**
3. Should display JSON with group_id, created_at, pubkey, etc.
4. Logs should show fetch timestamp

## What Gets Logged

### Frontend (Debug Panel)
- Command execution start/end
- Response status (✓ or ✗)
- Data sizes and IDs
- User actions

### Backend (./logs/foggy_cloud.log)
- App startup and version
- Each command call with parameters
- Group/Identity creation details
- Error/warning messages
- QR generation results

## Troubleshooting

### No logs appearing
- Check browser console (F12)
- Check `./logs/foggy_cloud.log` for backend
- Ensure logger initialized (first line should appear on startup)

### QR generation fails
- Check if group exists (create group first)
- Check file permissions for `./logs/` directory
- Check for PNG encoding errors in logs

### Commands not responding
- Check browser console for network errors
- Ensure Tauri dev server is running
- Verify @tauri-apps/api is installed

## Command Signatures (for direct testing)

```typescript
// Create Group
await invoke('create_group', {
  req: {
    group_name: string,
    display_name: string,
  }
})

// Join Group
await invoke('join_group', {
  req: {
    qr_json: string, // JSON payload
    display_name: string,
  }
})

// Generate QR
await invoke('generate_qr')

// Get Group Info
await invoke('get_group_info')

// Get Albums
await invoke('get_albums')

// Noop (test connection)
await invoke('noop')
```

## Next Steps (Stage 3)

- Network discovery (mDNS)
- Gossipsub peer discovery
- Multi-node testing
