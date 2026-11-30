// Release page for the helper app. Change this if you fork the project.
const RELEASES_URL = 'https://github.com/syentio/soundcloud-discord-presence/releases/latest';

const $ = (id) => document.getElementById(id);

function setCheck(name, level, text) {
  $(`${name}-dot`).className = `dot ${level}`;
  $(`${name}-text`).textContent = text;
}

function render(s) {
  const t = s?.track && Date.now() - s.track.seen < 5000 ? s.track : null; // tab closed: drop it
  $('track').hidden = !t;
  $('empty').hidden = !!t;
  if (t) {
    $('art').src = t.artwork || 'icons/icon128.png';
    $('title').textContent = t.title;
    $('title').href = t.url;
    $('artist').textContent = t.artist;
    $('state').textContent = t.playing ? 'Listening to SoundCloud' : 'Paused';
  }

  const notInstalled = s?.host === 'error' && /not found|forbidden/i.test(s.hostError || '');
  if (s?.host === 'connected') setCheck('host', 'ok', 'Running');
  else if (notInstalled) setCheck('host', 'bad', 'Not installed');
  else if (s?.host === 'error') setCheck('host', 'bad', s.hostError);
  else setCheck('host', '', 'Starts when you play a track');
  $('install').hidden = !notInstalled;

  if (s?.discord === 'connected') setCheck('discord', 'ok', t?.playing ? 'Showing on your profile' : 'Connected');
  else if (s?.discord === 'error') setCheck('discord', 'warn', s.discordError || 'Not connected');
  else setCheck('discord', '', 'Waiting for a track');
}

$('download').href = RELEASES_URL;

function refresh() {
  chrome.runtime.sendMessage({ type: 'status' }).then(render, () => render(null));
}
refresh();
setInterval(refresh, 1000);
