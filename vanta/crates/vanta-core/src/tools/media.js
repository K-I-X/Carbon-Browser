// The film or music of a page that matters most, and what the person wants it to do. Runs in the page, which isn't trusted.
(wish) => {
  // A sound of a second or two is a signal and not music.
  const all = [...document.querySelectorAll("video, audio")].filter((m) => m.readyState > 0 && (m.videoWidth || m.duration > 3));
  const size = (m) => (m.videoWidth ? m.clientWidth * m.clientHeight : 1), small = document.pictureInPictureElement;
  // A muted film that plays by itself is mostly decoration, so one with sound comes first.
  const worth = (m) => (m === small ? 4 : 0) + (m.paused || m.ended ? 0 : m.muted ? 1 : 2);
  const m = all.sort((a, b) => worth(b) - worth(a) || size(b) - size(a))[0];
  if (!m) return null;
  // What the site answers to a refusal is its own affair: the next look says what came of it.
  const quiet = (done) => done?.catch?.(() => {});
  if (wish === "play") quiet(m.play());
  else if (wish === "pause") m.pause();
  else if (wish?.go !== undefined) m.currentTime = Math.min(Math.max(0, wish.go), Number.isFinite(m.duration) ? m.duration : wish.go);
  else if (wish?.pictureInPicture === true) quiet(m.requestPictureInPicture());
  else if (wish?.pictureInPicture === false && small) quiet(document.exitPictureInPicture());
  const about = navigator.mediaSession?.metadata;
  return {
    title: about?.title || document.title, by: about?.artist || null, playing: !m.paused && !m.ended, at: m.currentTime, length: Number.isFinite(m.duration) ? m.duration : null,
    pictureInPicture: document.pictureInPictureElement === m, canPictureInPicture: m.tagName === "VIDEO" && m.videoWidth > 0 && document.pictureInPictureEnabled && !m.disablePictureInPicture,
  };
}
