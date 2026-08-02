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


function App() {
  const [albums, setAlbums] = useState<Album[]>([])
  const [currentScreen, setCurrentScreen] = useState<'gallery' | 'onboarding'>('onboarding')
  const [groupInfo, setGroupInfo] = useState<GroupInfo | null>(null)
  const [loading, setLoading] = useState(false)
  const [joinGroupId, setJoinGroupId] = useState('')
  const [showConfirmCreateGroup, setShowConfirmCreateGroup] = useState(false)

  const handleCreateGroup = async (confirm: boolean = false) => {
    if (groupInfo && !confirm) {
      setShowConfirmCreateGroup(true)
      return
    }

    try {
      setLoading(true)
      setShowConfirmCreateGroup(false)

      const result = await invoke<GroupInfo>('create_group', {
        req: {
          group_name: 'Test Group',
          display_name: 'Test User',
        },
      })

      setGroupInfo(result)
      setCurrentScreen('gallery')
    } catch (err) {
      console.error('Failed to create group:', err)
      alert(`Failed to create group: ${err}`)
    } finally {
      setLoading(false)
    }
  }

  const handleJoinGroup = async () => {
    if (!joinGroupId.trim()) {
      alert('Please enter a group ID')
      return
    }

    try {
      setLoading(true)

      const qrJson = JSON.stringify({
        v: 1,
        group_id: joinGroupId,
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

      setGroupInfo(result)
      setJoinGroupId('')
      setCurrentScreen('gallery')
    } catch (err) {
      console.error('Failed to join group:', err)
      alert(`Failed to join group: ${err}`)
    } finally {
      setLoading(false)
    }
  }


  return (
    <div className="app">
      <header className="app-header">
        <h1>Foggy Cloud v0.1.4</h1>
        <nav className="app-nav">
          <button onClick={() => setCurrentScreen('gallery')}>Gallery</button>
          <button onClick={() => setCurrentScreen('onboarding')}>Onboarding</button>
        </nav>
      </header>

      <main className="app-main">
        {currentScreen === 'gallery' && (
          <div className="gallery">
            <h2>Albums</h2>
            {groupInfo && (
              <div className="group-info">
                <p>
                  <strong>Group ID:</strong> <code>{groupInfo.group_id}</code>
                </p>
                <p>
                  <strong>Peer ID:</strong> <code>{groupInfo.peer_id}</code>
                </p>
                <p>
                  <strong>User:</strong> {groupInfo.display_name}
                </p>
              </div>
            )}
            {!groupInfo && (
              <p className="empty-state">Not connected to any group. Go to Onboarding to create or join.</p>
            )}
            {albums.length === 0 ? (
              <p className="empty-state">No albums yet.</p>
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
            {groupInfo ? (
              <div>
                <h2>Connected to Group</h2>
                <div className="group-info">
                  <p>
                    <strong>Group ID:</strong> <code>{groupInfo.group_id}</code>
                  </p>
                  <p>
                    <strong>Peer ID:</strong> <code>{groupInfo.peer_id}</code>
                  </p>
                  <p>
                    <strong>User:</strong> {groupInfo.display_name}
                  </p>
                </div>
                <p className="info-message">You are already connected to a group. You cannot create or join another group.</p>
              </div>
            ) : (
              <div>
                <h2>Get Started</h2>
                <div className="onboarding-options">
                  <button
                    className="btn-primary"
                    onClick={() => handleCreateGroup()}
                    disabled={loading}
                  >
                    {loading ? 'Creating...' : 'Create New Group'}
                  </button>
                  <div className="separator">OR</div>
                  <div className="join-group-section">
                    <label htmlFor="join-group-id">Join Group by ID:</label>
                    <input
                      id="join-group-id"
                      type="text"
                      value={joinGroupId}
                      onChange={(e) => setJoinGroupId(e.target.value)}
                      placeholder="Enter group ID"
                      disabled={loading}
                    />
                    <button
                      className="btn-secondary"
                      onClick={handleJoinGroup}
                      disabled={loading || !joinGroupId.trim()}
                    >
                      {loading ? 'Joining...' : 'Join Group'}
                    </button>
                  </div>
                </div>
              </div>
            )}

            {showConfirmCreateGroup && (
              <div className="modal-overlay">
                <div className="modal">
                  <h3>Already in a Group</h3>
                  <p>You are already connected to a group. Creating a new group will disconnect you from the current one.</p>
                  <p>Are you sure you want to create a new group?</p>
                  <div className="modal-actions">
                    <button className="btn-secondary" onClick={() => setShowConfirmCreateGroup(false)}>
                      Cancel
                    </button>
                    <button className="btn-danger" onClick={() => handleCreateGroup(true)}>
                      Yes, Create New Group
                    </button>
                  </div>
                </div>
              </div>
            )}
          </div>
        )}

      </main>
    </div>
  )
}

export default App
