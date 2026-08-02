import { useState } from 'react'
import './App.css'

interface Album {
  id: string
  name: string
  coverUrl?: string
}

function App() {
  const [albums, setAlbums] = useState<Album[]>([])
  const [currentScreen, setCurrentScreen] = useState<'gallery' | 'onboarding'>('onboarding')

  return (
    <div className="app">
      <header className="app-header">
        <h1>Foggy Cloud</h1>
        <nav className="app-nav">
          <button onClick={() => setCurrentScreen('gallery')}>Gallery</button>
          <button onClick={() => setCurrentScreen('onboarding')}>Settings</button>
        </nav>
      </header>

      <main className="app-main">
        {currentScreen === 'gallery' && (
          <div className="gallery">
            <h2>Albums</h2>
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
              <button className="btn-primary">Create Group</button>
              <button className="btn-secondary">Join Group (Scan QR)</button>
            </div>
          </div>
        )}
      </main>
    </div>
  )
}

export default App
