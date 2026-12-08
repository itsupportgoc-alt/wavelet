<p align="center"><img src="android/wavelet-icon-512.png" width="140" alt="Wavelet icon"></p>

# Wavelet

Wavelet is an ad-free music player built with Rust and egui. It runs on Windows and Android.

## Download for Windows

**[Download Wavelet.exe for Windows (version 0.11.7)](https://github.com/itsupportgoc-alt/wavelet/raw/main/app/dist/Wavelet.exe)**

How to install:

1. Open the link above on your computer and download `Wavelet.exe` into a folder you keep, such as your Documents folder.
2. Double-click `Wavelet.exe`. Windows may warn that the publisher is unknown, because the file is not signed: choose **More info**, then **Run anyway**.
3. Right-click the file and pick **Send to > Desktop (create shortcut)** so Wavelet is one click away.

Works on Windows 10 and 11, 64-bit. Nothing else needs installing: the app keeps your songs and settings in your own user folder.

## Download for Android

**[⬇ Download Wavelet.apk (version 0.11.7)](https://github.com/itsupportgoc-alt/wavelet/raw/main/app/dist/Wavelet.apk)**

New in 0.11.7: Updates are now automatic. When a newer release exists, Windows downloads and replaces itself and restarts, and Android downloads the APK and asks your phone to install it (the phone still asks before it finishes). The Profile page now shows the update status instead of a manual install button.

New in 0.11.6: Every cover now follows its rounded corners the way the Home tiles do — the row pictures in the library, the mini player's cover and the player bar's cover are clipped to soft corners instead of square ones.

New in 0.11.5: The Home tiles are dressed the way Spotify draws them — a softer rounded card, the cover picture filling the left edge and clipped to the card's corners, a slightly larger label set a little further in, and tighter gaps between the tiles, on the phone and on the computer.

New in 0.11.4: A sideways swipe that starts on a Home shelf now moves that row and nothing else — the page underneath no longer drifts or keeps gliding when you let go — and the shelves run out to the edges of the screen, so the card peeking in is cut by the edge instead of stopping short of it.

New in 0.11.3: On a phone, the Home shelves slide sideways in a single row — two cards and the start of the next one, which you drag into view — instead of stacking into a grid. The desktop window is unchanged.

New in 0.11.2: The phone screens got a pass. The top bar now only appears when it holds something — the search field on Search, the way back on a page opened from a tab — so Home and Profile start right at the top. Home tiles are shorter and their labels no longer get cut off, song rows drop the number column and the header a phone can't use, the profile header is half as tall, and the mini player is a compact dark card above a slimmer tab bar.

New in 0.11.1: Wavelet wears the look of the music app everyone knows — a black page, deep grey panels, green play buttons and a search bar on every page. Updates are built in: the app tells you when a newer version exists, and on Windows one click installs it and starts the new one.

New in 0.11.0: Wavelet now reads Spotify's own catalogue. The top hits on Home are Spotify's real charts (Today's Top Hits and Top 50 Global), and searching looks things up on Spotify, so the songs you find are the songs people actually listen to — and each one still plays in full.

New in 0.10.0: songs now come with their lyrics. Open the words from the player and, when the service has timed them, they follow the song line by line — on the computer and on the phone.

How to install:

1. Open the link above on your Android phone and download `Wavelet.apk`.
2. Open the downloaded file. If the phone asks, allow your browser or Files app to **install unknown apps**.
3. Tap **Install**, then open **Wavelet**.

Works on Android 8.0 or newer, on 64-bit phones (most phones from 2017 onward).

## Updates

Wavelet asks GitHub for a newer version each time it starts, and shows what it finds on your Profile page, under **Updates**.

- **Windows:** it checks for a newer release on its own and, when one is found, downloads and replaces itself and restarts. If something blocks that, use the download link above instead.
- **Android:** it checks for a newer release on its own and, when one is found, downloads the APK and asks your phone to install it. Android always asks before it installs an app from outside the Play Store, so you confirm in the installer.

Every version is also listed on the [releases page](https://github.com/itsupportgoc-alt/wavelet/releases).

## Screenshots

### Windows

<p align="center">
  <img src="docs/screenshots/windows-home.png" width="49%" alt="Wavelet on Windows: home page">
  <img src="docs/screenshots/windows-search.png" width="49%" alt="Wavelet on Windows: search">
</p>

### Android

<p align="center">
  <img src="docs/screenshots/android-home.png" width="30%" alt="Wavelet on Android: home">
  <img src="docs/screenshots/android-playlist.png" width="30%" alt="Wavelet on Android: playlist">
  <img src="docs/screenshots/android-player.png" width="30%" alt="Wavelet on Android: now playing">
</p>

## Features

- Search a song catalogue and play every song in full (the whole track, not a 30-second preview) — on the computer and on your phone
- Liked songs, playlists, queue, shuffle and repeat
- Play music files from your own computer or phone

## Build it yourself

```
cargo run                 # desktop app (Windows)
.\build-android.ps1       # Android app -> dist\Wavelet.apk
```
