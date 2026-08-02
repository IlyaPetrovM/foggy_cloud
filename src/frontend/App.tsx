import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import './App.css'

interface Album {
  id: string
  name: string
  coverUrl?: string
}

interface GroupInfo {
  group_id: string
  group_name: string
  peer_id: string
  display_name: string
  pubkey: string
  created_at: number
}

interface QrCodeResponse {
  image_png_base64: string
}

function App() {
  const [albums, setAlbums] = useState<Album[]>([])
  const [currentScreen, setCurrentScreen] = useState<'gallery' | 'onboarding' | 'debug'>('onboarding')
  const [groupInfo, setGroupInfo] = useState<GroupInfo | null>(null)
  const [qrCode, setQrCode] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)
  const [logs, setLogs] = useState<string[]>([])

  const log = (msg: string, context?: string) => {
    const timestamp = new Date().toLocaleTimeString()
    const logMsg = `[${timestamp}] ${context ? `[${context}]` : ''} ${msg}`
    console.log(logMsg)
    setLogs((prev) => [...prev, logMsg])
  }

  const handleCreateGroup = async () => {
    try {
      setLoading(true)
      log('▶ Creating new group...', 'create_group')

      const result = await invoke<GroupInfo>('create_group', {
        req: {
          group_name: 'Test Group',
          display_name: 'Test User',
        },
      })

      log(`✓ COMPLETE | group='${result.group_name}' | peer_id='${result.peer_id.substring(0, 8)}...' | pubkey_len=${result.pubkey.length}`, 'create_group')
      setGroupInfo(result)
      setCurrentScreen('gallery')
    } catch (err) {
      log(`✗ FAILED | error: ${err}`, 'create_group')
    } finally {
      setLoading(false)
    }
  }

  const handleJoinGroup = async () => {
    try {
      setLoading(true)
      log('▶ Joining group via QR...', 'join_group')

      const qrJson = JSON.stringify({
        v: 1,
        group_id: 'test-group-123',
        group_pubkey: 'ed25519:test',
        invite_token: 'test-token',
        bootstrap: ['127.0.0.1:9999'],
        inviter_pubkey: 'ed25519:inviter',
      })

      const result = await invoke<GroupInfo>('join_group', {
        req: {
          qr_json: qrJson,
          display_name: 'Joining User',
        },
      })

      log(`✓ COMPLETE | group_id='${result.group_id.substring(0, 8)}...' | peer='${result.peer_id.substring(0, 8)}...'`, 'join_group')
      setGroupInfo(result)
      setCurrentScreen('gallery')
    } catch (err) {
      log(`✗ FAILED | error: ${err}`, 'join_group')
    } finally {
      setLoading(false)
    }
  }

  const handleGenerateQr = async () => {
    try {
      setLoading(true)
      log('▶ Generating QR code...', 'generate_qr')

      const result = await invoke<QrCodeResponse>('generate_qr')

      log(`✓ COMPLETE | size=${result.image_png_base64.length}B | base64_len=${result.image_png_base64.length}`, 'generate_qr')
      setQrCode(`data:image/png;base64,${result.image_png_base64}`)
    } catch (err) {
      log(`✗ FAILED | error: ${err}`, 'generate_qr')
    } finally {
      setLoading(false)
    }
  }

  const handleGetGroupInfo = async () => {
    try {
      setLoading(true)
      log('▶ Fetching group info...', 'get_group_info')

      const result = await invoke<GroupInfo>('get_group_info')

      log(`✓ COMPLETE | group_id='${result.group_id.substring(0, 8)}...' | created=${new Date(result.created_at * 1000).toLocaleString()}`, 'get_group_info')
      setGroupInfo(result)
    } catch (err) {
      log(`✗ FAILED | error: ${err}`, 'get_group_info')
    } finally {
      setLoading(false)
    }
  }

  const clearLogs = () => {
    setLogs([])
    const timestamp = new Date().toLocaleTimeString()
    setLogs([`[${timestamp}] [DEBUG] Logs cleared`])
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>Foggy Cloud</h1>
        <nav className="app-nav">
          <button onClick={() => setCurrentScreen('gallery')}>Gallery</button>
          <button onClick={() => setCurrentScreen('onboarding')}>Onboarding</button>
          <button onClick={() => setCurrentScreen('debug')}>Debug</button>
        </nav>
      </header>

      <main className="app-main">
        {currentScreen === 'gallery' && (
          <div className="gallery">
            <h2>Albums</h2>
            {groupInfo && (
              <div className="group-info">
                <p>
                  <strong>Group:</strong> {groupInfo.group_name}
                </p>
                <p>
                  <strong>Peer ID:</strong> {groupInfo.peer_id}
                </p>
                <p>
                  <strong>User:</strong> {groupInfo.display_name}
                </p>
              </div>
            )}
            {albums.length === 0 ? (
              <p className="empty-state">No albums yet. Create or join a group to get started.</p>
            ) : (
              <div className="album-grid">
                {albums.map((album) => (
                  <div key={album.id} className="album-card">
                    {album.coverUrl && <img src={album.coverUrl} alt={album.name} />}
                    <p>{album.name}</p>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}

        {currentScreen === 'onboarding' && (
          <div className="onboarding">
            <h2>Get Started</h2>
            <div className="onboarding-options">
              <button
                className="btn-primary"
                onClick={handleCreateGroup}
                disabled={loading}
              >
                {loading ? 'Creating...' : 'Create Group'}
              </button>
              <button
                className="btn-secondary"
                onClick={handleJoinGroup}
                disabled={loading}
              >
                {loading ? 'Joining...' : 'Join Group (QR)'}
              </button>
            </div>
          </div>
        )}

        {currentScreen === 'debug' && (
          <div className="debug-panel">
            <h2>Debug Console</h2>
            <div className="debug-controls">
              <button onClick={handleCreateGroup} disabled={loading}>
                Create Group
              </button>
              <button onClick={handleJoinGroup} disabled={loading}>
                Join Group
              </button>
              <button onClick={handleGenerateQr} disabled={loading}>
                Generate QR
              </button>
              <button onClick={handleGetGroupInfo} disabled={loading}>
                Get Group Info
              </button>
              <button onClick={clearLogs} className="btn-danger">
                Clear Logs
              </button>
            </div>

            {qrCode && (
              <div className="qr-display">
                <h3>Generated QR Code</h3>
                <img src={qrCode} alt="QR Code" style={{ maxWidth: '300px' }} />
              </div>
            )}

            {groupInfo && (
              <div className="group-details">
                <h3>Group Info</h3>
                <pre>{JSON.stringify(groupInfo, null, 2)}</pre>
              </div>
            )}

            <div className="logs-panel">
              <h3>Logs ({logs.length})</h3>
              <div className="logs-container">
                {logs.map((log, idx) => (
                  <div key={idx} className="log-entry">
                    {log}
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  )
}

export default App
