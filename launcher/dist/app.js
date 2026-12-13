/* Don Pollo Launcher - Static JS (no Node, no React) */
(() => {
  const tauri = window.__TAURI__ || {};
  const core = tauri.core || window.__TAURI_INTERNALS__ || {};
  const invoke = typeof core.invoke === 'function'
    ? core.invoke.bind(core)
    : async () => { throw new Error('Tauri no disponible'); };
  const listen = tauri.event && typeof tauri.event.listen === 'function'
    ? tauri.event.listen.bind(tauri.event)
    : async () => () => {};

  // ===== STATE =====
  let activeTab = 'start';
  let gpuInfo = null;
  let graphicsSettings = null;
  let problems = [];
  let runtimes = [];
  let languages = [];
  let gamePath = '';

  // ===== DOM REFERENCES =====
  const tabsEl = document.getElementById('tabs');
  const mainEl = document.getElementById('main-content');
  const statusEl = document.getElementById('status-bar');

  // ===== TABS CONFIG =====
  const TABS = [
    { id: 'start', label: 'Inicio', icon: 'play' },
    { id: 'graphics', label: 'Gráficos', icon: 'monitor' },
    { id: 'controls', label: 'Controles', icon: 'gamepad' },
    { id: 'problems', label: 'Problemas', icon: 'wrench' },
    { id: 'runtimes', label: 'Runtimes', icon: 'download' },
    { id: 'language', label: 'Idioma', icon: 'globe' },
    { id: 'saves', label: 'Partidas', icon: 'database' },
    { id: 'diagnostics', label: 'Diagnóstico', icon: 'activity' },
  ];

  const ICONS = {
    play: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="5 3 19 12 5 21 5 3"></polygon></svg>',
    monitor: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="3" width="20" height="14" rx="2" ry="2"></rect><line x1="8" y1="21" x2="16" y2="21"></line><line x1="12" y1="17" x2="12" y2="21"></line></svg>',
    gamepad: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="6" y1="11" x2="10" y2="11"></line><line x1="8" y1="9" x2="8" y2="13"></line><line x1="14" y1="11" x2="18" y2="11"></line><line x1="16" y1="9" x2="16" y2="13"></line><path d="M17.32 5H6.68a4 4 0 0 0-3.97 3.59A4.66 4.66 0 0 0 2 12.31V17.8c0 1.11.7 2.11 1.71 2.43a4.66 4.66 0 0 0 2.97 1.29H17.32a4 4 0 0 0 3.97-3.59 4.65 4.65 0 0 0 2.97-1.29 4.66 4.66 0 0 0 1.71-2.43V12.31a4.66 4.66 0 0 0-2.97-1.29A4 4 0 0 0 17.32 5z"></path></svg>',
    wrench: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"></path></svg>',
    download: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path><polyline points="7 10 12 15 17 10"></polyline><line x1="12" y1="15" x2="12" y2="3"></line></svg>',
    globe: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"></circle><line x1="2" y1="12" x2="22" y2="12"></line><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"></path></svg>',
    database: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><ellipse cx="12" cy="5" rx="9" ry="3"></ellipse><path d="M21 12c0 1.66-4 3-9 3s-9-1.34-9-3"></path><path d="M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5"></path></svg>',
    activity: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="22 12 18 12 15 21 9 3 6 12 2 12"></polyline></svg>',
    zap: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"></polygon></svg>',
    folder: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"></path></svg>',
    check: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="20 6 9 17 4 12"></polyline></svg>',
    cpu: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="2"></rect><rect x="9" y="9" width="6" height="6"></rect><line x1="9" y1="1" x2="9" y2="4"></line><line x1="15" y1="1" x2="15" y2="4"></line><line x1="9" y1="20" x2="9" y2="23"></line><line x1="15" y1="20" x2="15" y2="23"></line><line x1="1" y1="9" x2="4" y2="9"></line><line x1="20" y1="9" x2="23" y2="9"></line><line x1="1" y1="15" x2="4" y2="15"></line><line x1="20" y1="15" x2="23" y2="15"></line></svg>',
    memory: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2v20M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"></path></svg>',
  };

  // ===== INIT =====
  document.addEventListener('DOMContentLoaded', async () => {
    renderTabs();
    await loadAllData();
    showTab('start');
  });

  // ===== TABS RENDER =====
  function renderTabs() {
    tabsEl.innerHTML = TABS.map(t => `
      <button class="tab${t.id === activeTab ? ' active' : ''}" data-tab="${t.id}" aria-label="${t.label}">
        ${ICONS[t.icon]} <span>${t.label}</span>
      </button>
    `).join('');
    tabsEl.querySelectorAll('.tab').forEach(btn => {
      btn.addEventListener('click', () => showTab(btn.dataset.tab));
    });
  }

  function showTab(id) {
    activeTab = id;
    document.body.dataset.tab = id;
    tabsEl.querySelectorAll('.tab').forEach(btn => {
      btn.classList.toggle('active', btn.dataset.tab === id);
    });
    mainEl.innerHTML = renderTabContent(id);
    attachTabListeners(id);
  }

  function attachTabListeners(id) {
    switch (id) {
      case 'start': attachStartListeners(); break;
      case 'graphics': attachGraphicsListeners(); break;
      case 'problems': attachProblemsListeners(); break;
      case 'runtimes': attachRuntimesListeners(); break;
      case 'diagnostics': attachDiagnosticsListeners(); break;
    }
  }

  // ===== DATA LOADING =====
  async function loadAllData() {
    try {
      gpuInfo = await invoke('get_gpu_info');
      graphicsSettings = await invoke('get_graphics_settings');
      problems = await invoke('get_problems_list');
      runtimes = await invoke('get_runtimes_status');
      languages = await invoke('get_languages');
      updateStatusBar();
      if (activeTab === 'start') { showTab('start'); }
      else if (activeTab === 'graphics') { showTab('graphics'); }
      else if (activeTab === 'problems') { showTab('problems'); }
      else if (activeTab === 'runtimes') { showTab('runtimes'); }
      else if (activeTab === 'language') { showTab('language'); }
      else if (activeTab === 'diagnostics') { showTab('diagnostics'); }
    } catch (e) {
      console.error('Failed to load data:', e);
      statusEl.textContent = 'Error cargando datos';
    }
  }

  function updateStatusBar() {
    if (gpuInfo) {
      statusEl.innerHTML = `${ICONS.cpu} ${gpuInfo.name} (${gpuInfo.vram_mb} MB)  ${ICONS.memory} VRAM: ${gpuInfo.vram_mb} MB`;
    }
  }

  // ===== TAB RENDERERS =====
  function renderTabContent(id) {
    switch (id) {
      case 'start': return renderStartTab();
      case 'graphics': return renderGraphicsTab();
      case 'controls': return renderControlsTab();
      case 'problems': return renderProblemsTab();
      case 'runtimes': return renderRuntimesTab();
      case 'language': return renderLanguageTab();
      case 'saves': return renderSavesTab();
      case 'diagnostics': return renderDiagnosticsTab();
      default: return '<div class="loading">Cargando...</div>';
    }
  }

  function renderStartTab() {
    return `
      <div class="tab-content start-tab active">
        <div class="hero-head">
          <div class="hero-kicker"><span class="dot"></span> Xbox Series S/X Compatibility Layer</div>
          <h1 class="hero-title">DON <span>POLLO</span></h1>
          <p class="hero-sub">Tu biblioteca de Xbox en PC con ajustes de rendimiento listos para jugar. Selecciona el juego y pulsa Jugar.</p>
        </div>

        <div class="start-grid">
        <div class="card gpu-card">
          <h2>Detección del Sistema</h2>
          ${gpuInfo ? `
            <div class="gpu-info">
              <div class="gpu-main">
                <div class="gpu-name">${escapeHtml(gpuInfo.name)}</div>
                <div class="gpu-details">
                  <span><strong>VRAM:</strong> ${gpuInfo.vram_mb} MB</span>
                  <span><strong>Driver:</strong> ${escapeHtml(gpuInfo.driver_version || 'Desconocido')}</span>
                  <span><strong>Fabricante:</strong> ${escapeHtml(gpuInfo.vendor || 'Desconocido')}</span>
                </div>
              </div>
              <div class="recommendations">
                <div class="rec-item"><span class="rec-label">Consola recomendada</span><span class="rec-value">${escapeHtml(gpuInfo.recommended_console || 'Series S')}</span></div>
                <div class="rec-item"><span class="rec-label">Upscaler</span><span class="rec-value">${escapeHtml(gpuInfo.recommended_upscaler || 'auto')}</span></div>
                <div class="rec-item"><span class="rec-label">Frame Gen</span><span class="rec-value">${gpuInfo.recommended_framegen ? 'ON (2x)' : 'OFF'}</span></div>
              </div>
            </div>
          ` : '<div class="loading">Detectando hardware...</div>'}
        </div>

        <div class="card game-card">
          <h2>Selección del Juego</h2>
          <div class="game-path">
            <input type="text" id="game-path-input" class="path-input" value="${escapeHtml(gamePath)}" placeholder="Selecciona la carpeta que contiene game_scarlett_master.exe" readonly>
            <button class="btn btn-secondary" id="browse-game-btn">${ICONS.folder} Examinar</button>
          </div>
          <div class="game-actions">
            <button class="btn btn-primary" id="apply-rec-btn" ${!gpuInfo ? 'disabled' : ''}>${ICONS.zap} Aplicar ajustes recomendados</button>
            <button class="btn btn-success" id="launch-btn" ${!gamePath ? 'disabled' : ''}>${ICONS.play} Lanzar juego</button>
          </div>
        </div>

        <div class="card quick-links">
          <h2>Acciones rápidas</h2>
          <div class="quick-grid">
            <button class="quick-btn" id="quick-play">${ICONS.play}<span>Jugar</span></button>
            <button class="quick-btn" id="quick-saves">${ICONS.database}<span>Partidas</span></button>
            <button class="quick-btn" id="quick-diag">${ICONS.activity}<span>Diagnóstico</span></button>
          </div>
        </div>
        </div>
      </div>
    `;
  }

  function renderGraphicsTab() {
    if (!graphicsSettings) return '<div class="loading">Cargando ajustes gráficos...</div>';

    const resolutions = [
      [3840,2160],[3440,1440],[3200,1800],[2560,1440],[2560,1600],[2560,1080],
      [1920,1080],[1920,1200],[1680,1050],[1600,900],[1366,768],[1280,720]
    ];
    const resOptions = resolutions.map(([w,h]) => `<option value="${w}x${h}"${graphicsSettings.resolution[0]===w && graphicsSettings.resolution[1]===h ? ' selected' : ''}>${w}x${h}</option>`).join('');
    const upscalers = ['auto','dlss','fsr','xess','dittosr','none'];
    const upOptions = upscalers.map(u => `<option value="${u}"${graphicsSettings.upscaler===u?' selected':''}>${u.toUpperCase()}</option>`).join('');
    const upModes = ['native','ultra_quality','quality','balanced','performance','ultra_performance'];
    const upModeOptions = upModes.map(m => `<option value="${m}"${graphicsSettings.upscaler_mode===m?' selected':''}>${m.replace(/_/g,' ')}</option>`).join('');
    const fgModes = ['off','2x','3x','4x'];
    const fgOptions = fgModes.map(m => `<option value="${m}"${graphicsSettings.frame_gen_mode===m?' selected':''}>${m=== 'off'?'Desactivado':m}</option>`).join('');

    return `
      <div class="tab-content graphics-tab active">
        <div class="card">
          <h2>Resolución y Pantalla</h2>
          <div class="setting-grid">
            <div class="setting-item">
              <label>Resolución</label>
              <select id="gfx-resolution">${resOptions}</select>
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="gfx-fullscreen"${graphicsSettings.fullscreen?' checked':''}><span>Pantalla completa</span></label>
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="gfx-vsync"${graphicsSettings.vsync?' checked':''}><span>VSync</span></label>
            </div>
            <div class="setting-item">
              <label>Límite FPS (0 = ilimitado)</label>
              <input type="number" id="gfx-fps-limit" class="input" value="${graphicsSettings.fps_limit || 0}" min="0" max="360">
            </div>
          </div>
        </div>

        <div class="card">
          <h2>Escalado y Generación de Frames</h2>
          <div class="setting-grid">
            <div class="setting-item">
              <label>Upscaler</label>
              <select id="gfx-upscaler">${upOptions}</select>
            </div>
            <div class="setting-item">
              <label>Modo calidad</label>
              <select id="gfx-upscaler-mode">${upModeOptions}</select>
            </div>
            <div class="setting-item">
              <label>Frame Generation</label>
              <select id="gfx-frame-gen">${fgOptions}</select>
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="gfx-reflex"${graphicsSettings.reflex?' checked':''}><span>NVIDIA Reflex (Baja latencia)</span></label>
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="gfx-hdr"${graphicsSettings.hdr?' checked':''}><span>HDR10</span></label>
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="gfx-ultrawide"${graphicsSettings.ultrawide?' checked':''}><span>Ultrawide</span></label>
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="gfx-raytracing"${graphicsSettings.ray_tracing?' checked':''}><span>Ray Tracing</span></label>
            </div>
          </div>
        </div>

        <div class="card">
          <h2>Post-Procesado y Efectos de Pantalla</h2>
          <p class="setting-description">Todos activados por defecto (respeta el aspecto original). Desactiva para deshabilitar.</p>
          <div class="setting-grid">
            ${['motion_blur','depth_of_field','vignette','aim_vignette','dark_edges','heat_haze'].map(key => {
              const label = key.replace(/_/g,' ').replace(/\b\w/g,c=>c.toUpperCase());
              const val = graphicsSettings.post_fx?.[key];
              return `<div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-post-${key}" data-key="${key}"${val?' checked':''}><span>${label}</span></label></div>`;
            }).join('')}
          </div>
        </div>
      </div>
    `;
  }

  function renderControlsTab() {
    return `
      <div class="tab-content controls-tab active">
        <div class="card">
          <h2>Ajustes de Entrada</h2>
          <p class="setting-description">Configura ratón, teclado y mando. Pulsa F10 en el juego para editor en vivo.</p>
          <div class="setting-grid">
            <div class="setting-item">
              <label>Modo de entrada</label>
              <select><option value="auto">Auto</option><option value="mnk">Ratón y teclado</option><option value="pad">Mando</option></select>
            </div>
            <div class="setting-item">
              <label>Indicadores de botones</label>
              <select><option value="auto">Auto</option><option value="playstation">PlayStation</option><option value="keys">Teclas</option><option value="xbox">Xbox</option></select>
            </div>
            <div class="setting-item">
              <label>Sensibilidad ratón: <span id="mouse-sens-val">1.00</span></label>
              <input type="range" id="mouse-sens" min="0.1" max="3" step="0.05" value="1">
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox"><span>Invertir eje Y</span></label>
            </div>
            <div class="setting-item">
              <label>Zona muerta mando: <span id="deadzone-val">0.15</span></label>
              <input type="range" id="deadzone" min="0" max="0.5" step="0.01" value="0.15">
            </div>
          </div>
        </div>

        <div class="card">
          <h2>DualSense / DualShock 4</h2>
          <div class="setting-grid">
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" checked><span>Habilitar DualSense HID</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" checked><span>Barra de luz</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" checked><span>Gatillos adaptativos</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" checked><span>Vibración</span></label></div>
          </div>
        </div>

        <div class="card">
          <h2>Asignación de Teclas</h2>
          <p class="setting-description">Haz clic en cualquier asignación para cambiarla. Reiniciar a defecto abajo.</p>
          <div class="bindings-grid" id="bindings-grid"></div>
          <button class="btn btn-secondary mt-4" id="reset-bindings">Reiniciar a defecto</button>
        </div>
      </div>
    `;
  }

  function renderProblemsTab() {
    if (!problems.length) return '<div class="card"><h2>Problemas Comunes y Soluciones</h2><p class="setting-description">No hay problemas detectados.</p></div>';
    return `
      <div class="tab-content problems-tab active">
        <div class="card">
          <h2>Problemas Comunes y Soluciones</h2>
          <p class="setting-description">Soluciones de un clic para problemas habituales. Los ajustes expertos están marcados.</p>
          <div class="problems-list">
            ${problems.map(p => `
              <div class="problem-item${p.is_expert?' expert':''}${p.auto_applied?' auto':''}" data-id="${escapeHtml(p.id)}">
                <div class="problem-info">
                  <h3>${escapeHtml(p.title)}</h3>
                  <p>${escapeHtml(p.description)}</p>
                  ${p.is_expert?'<span class="expert-badge">Experto</span>':''}
                  ${p.auto_applied?'<span class="auto-badge">Aplicado automáticamente</span>':''}
                </div>
                <button class="btn ${p.auto_applied?'btn-success':'btn-primary'}" ${p.auto_applied?'disabled':''}>${p.auto_applied?'Aplicado':escapeHtml(p.fix_action)}</button>
              </div>
            `).join('')}
          </div>
          <button class="btn btn-danger mt-4" id="reset-all">Reiniciar todo a defecto</button>
        </div>
      </div>
    `;
  }

  function renderRuntimesTab() {
    if (!runtimes.length) return '<div class="card"><h2>Dependencias de Runtime</h2><p class="setting-description">No hay información de runtimes.</p></div>';
    return `
      <div class="tab-content runtimes-tab active">
        <div class="card">
          <h2>Dependencias de Runtime</h2>
          <p class="setting-description">Runtimes requeridos y opcionales. Pulsa Descargar para obtener los que falten.</p>
          <div class="runtimes-table">
            <table>
              <thead><tr><th>Runtime</th><th>Versión</th><th>Estado</th><th>Requerido</th><th>Acción</th></tr></thead>
              <tbody>
                ${runtimes.map(rt => `
                  <tr>
                    <td>${escapeHtml(rt.name)}</td>
                    <td>${escapeHtml(rt.version || '-')}</td>
                    <td><span class="${rt.installed?'status-installed':'status-missing'}">${rt.installed?'✔ Instalado':'✘ Falta'}</span></td>
                    <td>${rt.required?'Sí':'Opcional'}</td>
                    <td>${!rt.installed?`<button class="btn btn-sm btn-primary" data-name="${escapeHtml(rt.name)}">Descargar</button>`:''}</td>
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
          <button class="btn btn-secondary mt-4" id="verify-runtimes">Verificar todos</button>
        </div>
      </div>
    `;
  }

  function renderLanguageTab() {
    if (!languages.length) return '<div class="card"><h2>Idioma del Launcher</h2><p class="setting-description">No hay idiomas disponibles.</p></div>';
    return `
      <div class="tab-content language-tab active">
        <div class="card">
          <h2>Idioma del Launcher</h2>
          <p class="setting-description">Selecciona el idioma de la interfaz. Requiere reinicio.</p>
          <div class="languages-grid">
            ${languages.map(l => `
              <button class="lang-btn" data-code="${escapeHtml(l.code)}">
                <span class="lang-native">${escapeHtml(l.native_name)}</span>
                <span class="lang-en">${escapeHtml(l.name)}</span>
              </button>
            `).join('')}
          </div>
        </div>
      </div>
    `;
  }

  function renderSavesTab() {
    return `
      <div class="tab-content saves-tab active">
        <div class="card">
          <h2>Migración de Partidas</h2>
          <p class="setting-description">Importa partidas de Darner, Victory, Foxhound, LarpCity.</p>
          <button class="btn btn-primary" id="migrate-saves">Auto-detectar y migrar</button>
          <button class="btn btn-secondary ml-2" id="backup-saves">Respaldar partidas actuales</button>
        </div>
      </div>
    `;
  }

  function renderDiagnosticsTab() {
    return `
      <div class="tab-content diagnostics-tab active">
        <div class="card">
          <h2>Diagnóstico</h2>
          <div class="diag-grid">
            <button class="diag-btn" id="diag-zip">${ICONS.activity} Comprimir logs para reporte</button>
            <button class="diag-btn" id="diag-shaders">${ICONS.zap} Preparar shaders (offline)</button>
            <button class="diag-btn" id="diag-perf">${ICONS.cpu} Estadísticas de rendimiento</button>
          </div>
        </div>
      </div>
    `;
  }

  // ===== TAB LISTENERS =====
  function attachStartListeners() {
    const input = document.getElementById('game-path-input');
    document.getElementById('browse-game-btn').addEventListener('click', async () => {
      try {
        const folder = await invoke('select_game_folder');
        if (folder) { gamePath = folder; input.value = folder; enableLaunch(); }
      } catch (e) { console.error(e); }
    });
    document.getElementById('apply-rec-btn').addEventListener('click', async () => {
      const btn = document.getElementById('apply-rec-btn');
      btn.disabled = true; btn.textContent = 'Aplicando...';
      try { await invoke('apply_recommended_settings'); graphicsSettings = await invoke('get_graphics_settings'); showTab('graphics'); }
      catch (e) { console.error(e); }
      finally { btn.disabled = false; btn.innerHTML = `${ICONS.zap} Aplicar ajustes recomendados`; }
    });
    document.getElementById('launch-btn').addEventListener('click', async () => {
      if (!gamePath) return;
      const btn = document.getElementById('launch-btn');
      btn.disabled = true; btn.textContent = 'Lanzando...';
      try { await invoke('launch_game'); }
      catch (e) { console.error(e); }
      finally { btn.disabled = false; btn.innerHTML = `${ICONS.play} Lanzar juego`; }
    });
    document.getElementById('quick-play').addEventListener('click', () => { if (gamePath) document.getElementById('launch-btn').click(); });
    document.getElementById('quick-saves').addEventListener('click', () => showTab('saves'));
    document.getElementById('quick-diag').addEventListener('click', () => showTab('diagnostics'));
    function enableLaunch() { document.getElementById('launch-btn').disabled = !gamePath; }
  }

  function attachGraphicsListeners() {
    const controls = {
      'gfx-resolution': (v) => { const [w,h] = v.split('x').map(Number); return {resolution: [w,h]}; },
      'gfx-fullscreen': (v) => ({fullscreen: v}),
      'gfx-vsync': (v) => ({vsync: v}),
      'gfx-fps-limit': (v) => ({fps_limit: parseInt(v) || null}),
      'gfx-upscaler': (v) => ({upscaler: v}),
      'gfx-upscaler-mode': (v) => ({upscaler_mode: v}),
      'gfx-frame-gen': (v) => ({frame_gen_mode: v}),
      'gfx-reflex': (v) => ({reflex: v}),
      'gfx-hdr': (v) => ({hdr: v}),
      'gfx-ultrawide': (v) => ({ultrawide: v}),
      'gfx-raytracing': (v) => ({ray_tracing: v}),
    };
    Object.entries(controls).forEach(([id, mapper]) => {
      const el = document.getElementById(id);
      if (!el) return;
      el.addEventListener('change', async () => {
        const val = el.type === 'checkbox' ? el.checked : el.value;
        const payload = mapper(val);
        try {
          await invoke('update_graphics_settings', { req: payload });
          graphicsSettings = await invoke('get_graphics_settings');
        } catch (e) { console.error(e); }
      });
    });
    document.querySelectorAll('[id^="gfx-post-"]').forEach(el => {
      el.addEventListener('change', async () => {
        const key = el.dataset.key;
        const val = el.checked;
        try {
          await invoke('update_graphics_settings', { req: { post_fx: { [key]: val } } });
          graphicsSettings = await invoke('get_graphics_settings');
        } catch (e) { console.error(e); }
      });
    });
  }

  function attachProblemsListeners() {
    document.querySelectorAll('.problem-item button').forEach(btn => {
      btn.addEventListener('click', async () => {
        const item = btn.closest('.problem-item');
        const id = item.dataset.id;
        btn.disabled = true; btn.textContent = 'Aplicando...';
        try { await invoke('apply_fix', { problem_id: id }); problems = await invoke('get_problems_list'); showTab('problems'); }
        catch (e) { console.error(e); btn.disabled = false; btn.textContent = 'Aplicar'; }
      });
    });
    document.getElementById('reset-all').addEventListener('click', async () => {
      try { await invoke('reset_to_defaults'); problems = await invoke('get_problems_list'); showTab('problems'); }
      catch (e) { console.error(e); }
    });
  }

  function attachRuntimesListeners() {
    document.querySelectorAll('.runtimes-table button[data-name]').forEach(btn => {
      btn.addEventListener('click', async () => {
        const name = btn.dataset.name;
        btn.disabled = true; btn.textContent = 'Descargando...';
        try { await invoke('download_runtime', { name }); runtimes = await invoke('get_runtimes_status'); showTab('runtimes'); }
        catch (e) { console.error(e); btn.disabled = false; btn.textContent = 'Descargar'; }
      });
    });
    document.getElementById('verify-runtimes').addEventListener('click', async () => {
      try { await invoke('verify_runtimes'); runtimes = await invoke('get_runtimes_status'); showTab('runtimes'); }
      catch (e) { console.error(e); }
    });
  }

  function attachDiagnosticsListeners() {
    document.getElementById('diag-zip').addEventListener('click', async () => {
      const btn = document.getElementById('diag-zip');
      btn.disabled = true; btn.textContent = 'Comprimiendo...';
      try { const path = await invoke('zip_logs'); alert(`Logs guardados en: ${path}`); }
      catch (e) { console.error(e); alert('Error comprimiendo logs'); }
      finally { btn.disabled = false; btn.innerHTML = `${ICONS.activity} Comprimir logs para reporte`; }
    });
    document.getElementById('diag-shaders').addEventListener('click', async () => {
      const btn = document.getElementById('diag-shaders');
      btn.disabled = true; btn.textContent = 'Preparando...';
      try { await invoke('prepare_shaders', { game_path: '' }); alert('Shaders preparados en caché'); }
      catch (e) { console.error(e); alert('Error preparando shaders'); }
      finally { btn.disabled = false; btn.innerHTML = `${ICONS.zap} Preparar shaders (offline)`; }
    });
    document.getElementById('diag-perf').addEventListener('click', async () => {
      try { const stats = await invoke('get_performance_stats'); alert(JSON.stringify(stats, null, 2)); }
      catch (e) { console.error(e); alert('Error obteniendo stats'); }
    });
  }

  // ===== CONTROLS TAB INIT =====
  // render controls tab bindings after DOM ready
  document.addEventListener('click', (e) => {
    if (e.target.id === 'reset-bindings') {
      invoke('reset_key_bindings');
    }
  });

  // sliders live update
  document.addEventListener('input', (e) => {
    if (e.target.id === 'mouse-sens') {
      document.getElementById('mouse-sens-val').textContent = parseFloat(e.target.value).toFixed(2);
    }
    if (e.target.id === 'deadzone') {
      document.getElementById('deadzone-val').textContent = parseFloat(e.target.value).toFixed(2);
    }
  });

  // ===== WINDOW CONTROLS =====
  function initWindowControls() {
    const tauriWindow = window.__TAURI__ && window.__TAURI__.window;
    if (!tauriWindow || typeof tauriWindow.getCurrentWindow !== 'function') return;
    const appWindow = tauriWindow.getCurrentWindow();
    const bind = (id, action) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', (e) => {
        e.stopPropagation();
        try { const p = action(); if (p && p.catch) p.catch(console.error); } catch (err) { console.error(err); }
      });
    };
    bind('win-min', () => appWindow.minimize());
    bind('win-max', () => appWindow.toggleMaximize());
    bind('win-close', () => appWindow.close());
    const strip = document.querySelector('.drag-strip');
    if (strip) strip.addEventListener('dblclick', () => {
      try { const p = appWindow.toggleMaximize(); if (p && p.catch) p.catch(console.error); } catch (err) { console.error(err); }
    });
  }
  initWindowControls();

  // ===== UTIL =====
  function escapeHtml(str) {
    if (!str) return '';
    return String(str).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  }
})();