const { invoke } = window.__TAURI__.core;
const { open } = window.__TAURI__.dialog;

let currentStep = 1;
let selectedIso = null;

function goTo(step) {
  document.querySelectorAll('.panel').forEach(p => p.classList.remove('active'));
  document.getElementById(`panel-${step}`).classList.add('active');

  document.querySelectorAll('.step').forEach(s => {
    const n = parseInt(s.dataset.step);
    s.classList.remove('active', 'done');
    if (n === step) s.classList.add('active');
    else if (n < step) s.classList.add('done');
  });

  currentStep = step;

  if (step === 3) startInstall();
}

async function browseIso() {
  const selected = await open({
    multiple: false,
    filters: [{
      name: 'GPL ISO',
      extensions: ['iso', 'img', 'bin', 'cue']
    }]
  });

  if (selected) {
    selectedIso = selected;
    document.getElementById('iso-path').value = selected;

    const statusEl = document.getElementById('iso-status');
    statusEl.classList.remove('hidden', 'error', 'ok');
    statusEl.textContent = 'Validating ISO...';
    statusEl.classList.add('ok');

    try {
      const lang = await invoke('detect_language', { isoPath: selected });
      statusEl.textContent = `GPL detected — Language: ${lang}`;
      statusEl.classList.add('ok');
      document.getElementById('btn-next-2').disabled = false;
    } catch (e) {
      statusEl.textContent = `Not a valid GPL ISO: ${e}`;
      statusEl.classList.remove('ok');
      statusEl.classList.add('error');
      document.getElementById('btn-next-2').disabled = true;
    }
  }
}

async function startInstall() {
  const fill = document.getElementById('progress-fill');
  const text = document.getElementById('progress-text');
  const log = document.getElementById('log');
  const btnBack = document.getElementById('btn-back-3');

  log.innerHTML = '';
  btnBack.disabled = true;

  function appendLog(msg, cls) {
    const div = document.createElement('div');
    div.className = `log-entry ${cls || ''}`;
    div.textContent = msg;
    log.appendChild(div);
    log.scrollTop = log.scrollHeight;
  }

  try {
    fill.style.width = '10%';
    text.textContent = 'Extracting ISO...';
    appendLog(`Opening ${selectedIso}...`);

    const result = await invoke('install_game', {
      isoPath: selectedIso,
      targetPath: 'C:\\Sierra\\GPL'
    });

    appendLog(result, 'success');
    fill.style.width = '50%';
    text.textContent = 'Applying patches...';
    appendLog('Applying community patches...');

    const patches = await invoke('apply_patches', {
      targetPath: 'C:\\Sierra\\GPL'
    });

    let applied = 0;
    let failed = 0;
    for (const r of patches) {
      if (r.success) {
        applied++;
        appendLog(`  [OK] ${r.patch_id}`, 'success');
      } else {
        failed++;
        appendLog(`  [FAIL] ${r.patch_id}: ${r.error || 'unknown'}`, 'error');
      }
    }

    fill.style.width = '100%';
    text.textContent = 'Done';
    appendLog(`\nPatches: ${applied} applied, ${failed} failed`);

    document.getElementById('done-message').textContent =
      `GPL installed. ${applied} patches applied.`;
    goTo(4);
  } catch (e) {
    appendLog(`Error: ${e}`, 'error');
    text.textContent = 'Installation failed';
    fill.style.width = '100%';
    fill.style.background = 'var(--accent)';
    btnBack.disabled = false;
  }
}
