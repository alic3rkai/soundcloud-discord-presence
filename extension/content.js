// Reads the SoundCloud player bar once a second and hands it to background.js.
// Uses title/aria attributes, not visible text, because labels are localised.
const q = (s) => document.querySelector(s);

function readPlayer() {
  const link = q('.playbackSoundBadge__titleLink');
  if (!link) return null;
  const bar = q('.playbackTimeline__progressWrapper');
  const bg = q('.playbackSoundBadge__avatar .image span')?.style.backgroundImage || '';
  const art = bg.match(/url\("?(https:\/\/[^"?)]+)/)?.[1];
  return {
    title: link.title,
    artist: q('.playbackSoundBadge__lightLink')?.title || '',
    url: link.href.split('?')[0],
    artwork: art ? art.replace('-t50x50.', '-t500x500.') : null,
    pos: Number(bar?.getAttribute('aria-valuenow')) || 0,
    dur: Number(bar?.getAttribute('aria-valuemax')) || 0,
    playing: !!q('.playControls__play.playing'),
  };
}

setInterval(() => {
  const state = readPlayer();
  if (state) chrome.runtime.sendMessage(state).catch(() => {});
}, 1000);
