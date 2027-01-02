// Runs apart from the page's own scripts: does something to the film or music that matters most, and returns how it is.
(async (act) => {
  const size = (m) => m.clientWidth * m.clientHeight;
  // shortcut: what plays in a frame of another site isn't found, look into frames when an embedded player is missed
  const all = [...document.querySelectorAll("video,audio")].filter((m) => m.currentSrc || m.srcObject);
  const plays = (m) => !m.paused && !m.ended;
  const m = all.find((m) => m === document.pictureInPictureElement) ?? all.find((m) => plays(m) && !m.muted) ?? all.find(plays) ?? all.sort((a, b) => size(b) - size(a))[0];
  if (!m) return null;
  if (act === "play") await m.play();
  else if (act === "pause") m.pause();
  else if (act && "go" in act) m.currentTime = Math.max(0, Math.min(act.go, Number.isFinite(m.duration) ? m.duration : act.go));
  else if (act?.pictureInPicture) await m.requestPictureInPicture();
  else if (act && document.pictureInPictureElement) await document.exitPictureInPicture();
  const about = navigator.mediaSession?.metadata;
  return {
    title: (about?.title || document.title).slice(0, 300), by: about?.artist?.slice(0, 200) || null, playing: plays(m), at: m.currentTime,
    length: Number.isFinite(m.duration) ? m.duration : null, pictureInPicture: document.pictureInPictureElement === m,
    canPictureInPicture: document.pictureInPictureEnabled && m.localName === "video" && !m.disablePictureInPicture && m.videoWidth > 0,
  };
})
