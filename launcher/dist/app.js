/* Don Pollo Launcher - UI logic. Vanilla JS, no build step. */
(() => {
  const tauri = window.__TAURI__ || {};
  const core = tauri.core || window.__TAURI_INTERNALS__ || {};
  const invoke = typeof core.invoke === 'function'
    ? core.invoke.bind(core)
    : async () => { throw new Error('Tauri no disponible'); };

  // ===== I18N =====
  const I18N = {
    es: {
      'tab.start': 'Inicio', 'tab.graphics': 'Gráficos', 'tab.controls': 'Controles',
      'tab.problems': 'Problemas', 'tab.runtimes': 'Runtimes', 'tab.language': 'Idioma',
      'tab.saves': 'Partidas', 'tab.diagnostics': 'Diagnóstico',
      'common.browse': 'Examinar', 'common.apply': 'Aplicar', 'common.download': 'Descargar',
      'common.installed': 'Instalado', 'common.missing': 'Falta', 'common.import': 'Importar',
      'common.restore': 'Restaurar', 'common.refresh': 'Actualizar', 'common.ok': 'OK',
      'common.warn': 'Atención', 'common.error': 'Error', 'common.info': 'Info',
      'common.applied': 'Aplicado', 'common.path': 'Ruta', 'common.version': 'Versión',
      'common.action': 'Acción', 'common.source': 'Origen', 'common.size': 'Tamaño',
      'common.modified': 'Modificado', 'common.files': 'archivos', 'common.none': 'Ninguno',
      'start.kicker': 'Xbox Series S/X Compatibility Layer',
      'start.sub': 'Tu biblioteca de Xbox en PC. Selecciona el juego y pulsa Jugar.',
      'start.gpu': 'Detección del sistema', 'start.vram': 'VRAM', 'start.driver': 'Driver',
      'start.vendor': 'Fabricante', 'start.recConsole': 'Consola recomendada',
      'start.upscaler': 'Upscaler', 'start.framegen': 'Frame Gen',
      'start.game': 'Selección del juego', 'start.gamePlaceholder': 'Carpeta que contiene el ejecutable del juego',
      'start.applyRec': 'Aplicar ajustes recomendados', 'start.launch': 'Lanzar juego',
      'start.stop': 'Detener juego', 'start.quick': 'Acciones rápidas', 'start.play': 'Jugar',
      'start.saves': 'Partidas', 'start.diag': 'Diagnóstico', 'start.detecting': 'Detectando hardware...',
      'start.backends': 'Backends instalados', 'start.noBackends': 'Ninguno (instálalos en Runtimes)',
      'start.selectFirst': 'Selecciona primero la carpeta del juego',
      'update.title': 'Actualización', 'update.check': 'Buscar actualizaciones',
      'update.checking': 'Comprobando versión...', 'update.available': 'Nueva versión disponible',
      'update.upToDate': 'Tienes la última versión', 'update.install': 'Actualizar ahora',
      'update.installing': 'Descargando...', 'update.current': 'actual',
      'update.noAsset': 'La release no incluye un paquete descargable.',
      'graphics.title': 'Resolución y pantalla', 'graphics.resolution': 'Resolución',
      'graphics.fullscreen': 'Pantalla completa', 'graphics.vsync': 'VSync',
      'graphics.fps': 'Límite FPS (0 = ilimitado)', 'graphics.console': 'Consola',
      'graphics.scaling': 'Escalado y generación de frames', 'graphics.upscaler': 'Upscaler',
      'graphics.fg': 'Frame Generation', 'graphics.reflex': 'Reflex (baja latencia)',
      'graphics.hdr': 'HDR10', 'graphics.ultrawide': 'Ultrawide',
      'graphics.note': 'Estos ajustes se guardan y se pasan al runtime al lanzar el juego.',
      'graphics.advanced': 'Reflex 2 y Neural Rendering',
      'graphics.frameWarp': 'Frame Warp (Reflex 2)',
      'graphics.frameWarpReach': 'Alcance del Frame Warp',
      'graphics.frameWarpWithFg': 'Mantener Frame Warp con Frame Generation',
      'graphics.neuralRendering': 'DLSS 5 Neural Rendering',
      'graphics.advancedNote': 'Solo se activan si el backend y la DLL correspondientes están instalados; el estado real se registra en el log y en el overlay (F10).',
      'controls.title': 'Mando y entrada', 'controls.deadzone': 'Zona muerta del mando',
      'controls.invertY': 'Invertir eje Y (mando)',
      'controls.note': 'La zona muerta y la inversión de Y se aplican al juego mediante el hook de XInput del runtime.',
      'controls.pads': 'Mandos conectados', 'controls.noPad': 'No hay mandos conectados',
      'controls.connected': 'Conectado', 'controls.buttons': 'Botones',
      'controls.leftStick': 'Stick izquierdo', 'controls.rightStick': 'Stick derecho',
      'controls.triggers': 'Gatillos',
      'problems.title': 'Problemas y soluciones',
      'problems.sub': 'Comprobaciones reales del sistema. Las correcciones que tocan el registro piden UAC.',
      'problems.checking': 'Comprobando...', 'problems.noFix': 'Sin corrección automática',
      'problems.reset': 'Reiniciar ajustes del launcher',
      'problems.pending': 'Pendiente de reinicio',
      'runtimes.title': 'Dependencias de runtime',
      'runtimes.sub': 'DLSS 310.9, Reflex 2 Frame Warp, DLSS 5 NR, Streamline, SM86 INT8, FSR y XeSS. Descargas verificadas por SHA-256 y copiadas junto al motor y al juego.',
      'runtimes.required': 'Requerido', 'runtimes.optional': 'Opcional',
      'runtimes.verify': 'Verificar todos', 'runtimes.downloading': 'Descargando...',
      'runtimes.hash': 'Verificado por SHA-256',
      'runtimes.recommended': 'Instalar recomendados',
      'runtimes.recommendedNote': 'Elige el set según tu GPU. DLSS 5 NR queda fuera por su tamaño (745 MB) y su carácter experimental.',
      'language.title': 'Idioma del launcher', 'language.sub': 'Se aplica al instante y se guarda para la próxima vez.',
      'saves.title': 'Partidas', 'saves.sub': 'Descubre, importa y respalda partidas de Don Pollo, VODKA y LarpCity.',
      'saves.import': 'Importar', 'saves.backup': 'Respaldar ahora', 'saves.backups': 'Copias de seguridad',
      'saves.noSaves': 'No hay partidas detectadas', 'saves.noBackups': 'No hay copias de seguridad',
      'saves.imported': 'Partida importada', 'saves.backupDone': 'Copia creada', 'saves.restored': 'Copia restaurada',
      'diag.title': 'Diagnóstico', 'diag.stats': 'Rendimiento del sistema', 'diag.cpu': 'CPU',
      'diag.ram': 'RAM', 'diag.gpu': 'GPU', 'diag.vram': 'VRAM', 'diag.fps': 'Último FPS del log',
      'diag.log': 'Último log', 'diag.noLog': 'Todavía no hay logs.',
      'diag.zip': 'Comprimir logs', 'diag.shaders': 'Preparar shaders', 'diag.openLogs': 'Abrir carpeta de logs',
      'diag.openData': 'Abrir carpeta de datos', 'diag.refreshStats': 'Actualizar estadísticas',
      'diag.refreshLog': 'Actualizar log', 'diag.zipDone': 'Logs comprimidos', 'diag.shadersDone': 'Shaders preparados',
      'status.ready': 'Sistema listo', 'status.missing': 'Falta el motor',
      'status.running': 'Juego en ejecución', 'status.working': 'Trabajando...',
      'toast.saved': 'Ajustes guardados', 'toast.gamePath': 'Carpeta del juego guardada',
      'toast.launched': 'Juego lanzado', 'toast.stopped': 'Juego detenido',
      'toast.notRunning': 'El juego no está en ejecución',
      'toast.lang': 'Idioma cambiado', 'toast.copied': 'Copia creada',
    },
    en: {
      'tab.start': 'Home', 'tab.graphics': 'Graphics', 'tab.controls': 'Controls',
      'tab.problems': 'Problems', 'tab.runtimes': 'Runtimes', 'tab.language': 'Language',
      'tab.saves': 'Saves', 'tab.diagnostics': 'Diagnostics',
      'common.browse': 'Browse', 'common.apply': 'Apply', 'common.download': 'Download',
      'common.installed': 'Installed', 'common.missing': 'Missing', 'common.import': 'Import',
      'common.restore': 'Restore', 'common.refresh': 'Refresh', 'common.ok': 'OK',
      'common.warn': 'Warning', 'common.error': 'Error', 'common.info': 'Info',
      'common.applied': 'Applied', 'common.path': 'Path', 'common.version': 'Version',
      'common.action': 'Action', 'common.source': 'Source', 'common.size': 'Size',
      'common.modified': 'Modified', 'common.files': 'files', 'common.none': 'None',
      'start.kicker': 'Xbox Series S/X Compatibility Layer',
      'start.sub': 'Your Xbox library on PC. Pick the game and press Play.',
      'start.gpu': 'System detection', 'start.vram': 'VRAM', 'start.driver': 'Driver',
      'start.vendor': 'Vendor', 'start.recConsole': 'Recommended console',
      'start.upscaler': 'Upscaler', 'start.framegen': 'Frame Gen',
      'start.game': 'Game selection', 'start.gamePlaceholder': 'Folder containing the game executable',
      'start.applyRec': 'Apply recommended settings', 'start.launch': 'Launch game',
      'start.stop': 'Stop game', 'start.quick': 'Quick actions', 'start.play': 'Play',
      'start.saves': 'Saves', 'start.diag': 'Diagnostics', 'start.detecting': 'Detecting hardware...',
      'start.backends': 'Installed backends', 'start.noBackends': 'None (install them in Runtimes)',
      'start.selectFirst': 'Select the game folder first',
      'update.title': 'Update', 'update.check': 'Check for updates',
      'update.checking': 'Checking version...', 'update.available': 'New version available',
      'update.upToDate': 'You have the latest version', 'update.install': 'Update now',
      'update.installing': 'Downloading...', 'update.current': 'current',
      'update.noAsset': 'The release has no downloadable package.',
      'graphics.title': 'Resolution and display', 'graphics.resolution': 'Resolution',
      'graphics.fullscreen': 'Fullscreen', 'graphics.vsync': 'VSync',
      'graphics.fps': 'FPS limit (0 = unlimited)', 'graphics.console': 'Console',
      'graphics.scaling': 'Scaling and frame generation', 'graphics.upscaler': 'Upscaler',
      'graphics.fg': 'Frame Generation', 'graphics.reflex': 'Reflex (low latency)',
      'graphics.hdr': 'HDR10', 'graphics.ultrawide': 'Ultrawide',
      'graphics.note': 'These settings are saved and forwarded to the runtime when the game launches.',
      'graphics.advanced': 'Reflex 2 and Neural Rendering',
      'graphics.frameWarp': 'Frame Warp (Reflex 2)',
      'graphics.frameWarpReach': 'Frame Warp reach',
      'graphics.frameWarpWithFg': 'Keep Frame Warp with Frame Generation',
      'graphics.neuralRendering': 'DLSS 5 Neural Rendering',
      'graphics.advancedNote': 'They only activate when the matching backend DLL is installed; the real state is logged and shown in the F10 overlay.',
      'controls.title': 'Controller and input', 'controls.deadzone': 'Controller deadzone',
      'controls.invertY': 'Invert Y axis (controller)',
      'controls.note': 'Deadzone and Y inversion are applied to the game by the runtime XInput hook.',
      'controls.pads': 'Connected controllers', 'controls.noPad': 'No controllers connected',
      'controls.connected': 'Connected', 'controls.buttons': 'Buttons',
      'controls.leftStick': 'Left stick', 'controls.rightStick': 'Right stick',
      'controls.triggers': 'Triggers',
      'problems.title': 'Problems and fixes',
      'problems.sub': 'Real system checks. Registry fixes ask for UAC.',
      'problems.checking': 'Checking...', 'problems.noFix': 'No automatic fix',
      'problems.reset': 'Reset launcher settings',
      'problems.pending': 'Pending reboot',
      'runtimes.title': 'Runtime dependencies',
      'runtimes.sub': 'DLSS 310.9, Reflex 2 Frame Warp, DLSS 5 NR, Streamline, SM86 INT8, FSR and XeSS. SHA-256 verified downloads copied next to the engine and the game.',
      'runtimes.required': 'Required', 'runtimes.optional': 'Optional',
      'runtimes.verify': 'Verify all', 'runtimes.downloading': 'Downloading...',
      'runtimes.hash': 'Verified by SHA-256',
      'runtimes.recommended': 'Install recommended',
      'runtimes.recommendedNote': 'Picks the set for your GPU. DLSS 5 NR stays optional because it is 745 MB and experimental.',
      'language.title': 'Launcher language', 'language.sub': 'Applied instantly and saved for next time.',
      'saves.title': 'Saves', 'saves.sub': 'Discover, import and back up Don Pollo, VODKA and LarpCity saves.',
      'saves.import': 'Import', 'saves.backup': 'Back up now', 'saves.backups': 'Backups',
      'saves.noSaves': 'No saves detected', 'saves.noBackups': 'No backups',
      'saves.imported': 'Save imported', 'saves.backupDone': 'Backup created', 'saves.restored': 'Backup restored',
      'diag.title': 'Diagnostics', 'diag.stats': 'System performance', 'diag.cpu': 'CPU',
      'diag.ram': 'RAM', 'diag.gpu': 'GPU', 'diag.vram': 'VRAM', 'diag.fps': 'Last FPS in log',
      'diag.log': 'Latest log', 'diag.noLog': 'No logs yet.',
      'diag.zip': 'Compress logs', 'diag.shaders': 'Prepare shaders', 'diag.openLogs': 'Open logs folder',
      'diag.openData': 'Open data folder', 'diag.refreshStats': 'Refresh stats',
      'diag.refreshLog': 'Refresh log', 'diag.zipDone': 'Logs compressed', 'diag.shadersDone': 'Shaders prepared',
      'status.ready': 'System ready', 'status.missing': 'Engine missing',
      'status.running': 'Game running', 'status.working': 'Working...',
      'toast.saved': 'Settings saved', 'toast.gamePath': 'Game folder saved',
      'toast.launched': 'Game launched', 'toast.stopped': 'Game stopped',
      'toast.notRunning': 'The game is not running',
      'toast.lang': 'Language changed', 'toast.copied': 'Backup created',
    },
  };
  let lang = 'es';
  const t = (key) => (I18N[lang] && I18N[lang][key]) || I18N.es[key] || key;

  // ===== STATE =====
  let activeTab = 'start';
  let gpuInfo = null;
  let launcher = null;
  let graphics = null;
  let controls = null;
  let problems = [];
  let runtimes = [];
  let languages = [];
  let saves = [];
  let backups = [];
  let stats = null;
  let logLines = [];
  let resolutions = [];
  let updateInfo = null;
  let gamepadTimer = null;

  const tabsEl = document.getElementById('tabs');
  const mainEl = document.getElementById('main-content');
  const statusEl = document.getElementById('status-bar');

  const TABS = [
    { id: 'start', label: 'tab.start', icon: 'play' },
    { id: 'graphics', label: 'tab.graphics', icon: 'monitor' },
    { id: 'controls', label: 'tab.controls', icon: 'gamepad' },
    { id: 'problems', label: 'tab.problems', icon: 'wrench' },
    { id: 'runtimes', label: 'tab.runtimes', icon: 'download' },
    { id: 'language', label: 'tab.language', icon: 'globe' },
    { id: 'saves', label: 'tab.saves', icon: 'database' },
    { id: 'diagnostics', label: 'tab.diagnostics', icon: 'activity' },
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
    cpu: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="2"></rect><rect x="9" y="9" width="6" height="6"></rect><line x1="9" y1="1" x2="9" y2="4"></line><line x1="15" y1="1" x2="15" y2="4"></line><line x1="9" y1="20" x2="9" y2="23"></line><line x1="15" y1="20" x2="15" y2="23"></line><line x1="1" y1="9" x2="4" y2="9"></line><line x1="20" y1="9" x2="23" y2="9"></line><line x1="1" y1="15" x2="4" y2="15"></line><line x1="20" y1="15" x2="23" y2="15"></line></svg>',
    memory: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2v20M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"></path></svg>',
  };

  // ===== UTIL =====
  function escapeHtml(str) {
    if (str === null || str === undefined) return '';
    return String(str).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  }
  function setStatus(kind, text) {
    statusEl.innerHTML = `<span class="status-left"><span class="dot ${kind}"></span> ${escapeHtml(text)}</span>`;
  }
  function toast(message, kind = 'info') {
    const wrap = document.getElementById('toast-wrap');
    const el = document.createElement('div');
    el.className = `toast toast-${kind}`;
    el.textContent = String(message);
    wrap.appendChild(el);
    setTimeout(() => el.remove(), 6000);
  }
  async function call(cmd, args, okMessage) {
    setStatus('busy', t('status.working'));
    try {
      const result = await invoke(cmd, args);
      setStatus('ok', t('status.ready'));
      if (okMessage) toast(okMessage, 'ok');
      return result;
    } catch (e) {
      const msg = typeof e === 'string' ? e : (e && e.message) || JSON.stringify(e);
      setStatus('err', t('common.error'));
      toast(msg, 'error');
      throw e;
    }
  }

  // ===== INIT =====
  document.addEventListener('DOMContentLoaded', async () => {
    await loadAll();
    renderTabs();
    showTab('start');
    checkUpdates(true);
  });

  async function checkUpdates(silent) {
    try {
      updateInfo = await invoke('check_update');
      if (!silent) {
        toast(updateInfo.available ? `${t('update.available')}: v${updateInfo.latest}` : t('update.upToDate'), updateInfo.available ? 'ok' : 'info');
        if (activeTab === 'start') showTab('start');
      } else if (updateInfo.available) {
        toast(`${t('update.available')}: v${updateInfo.latest}`, 'info');
      }
    } catch (e) {
      if (!silent) toast(typeof e === 'string' ? e : String(e), 'error');
    }
  }

  async function loadAll() {
    try {
      launcher = await invoke('get_launcher_state');
      lang = launcher.language === 'en' ? 'en' : 'es';
      gpuInfo = await invoke('get_gpu_info');
      graphics = await invoke('get_graphics_settings');
      languages = await invoke('get_languages');
      resolutions = await invoke('get_available_resolutions');
      updateChrome();
    } catch (e) {
      console.error(e);
      setStatus('err', t('common.error'));
    }
  }

  function updateChrome() {
    if (launcher) {
      document.getElementById('chip-console').textContent = launcher.console === 'series-x' ? 'Series X' : 'Series S';
      document.getElementById('chip-upscaler').textContent = String(launcher.upscaler || 'auto').toUpperCase();
      document.getElementById('chip-fg').textContent = launcher.frame_gen_mode === 'off' ? 'FG: OFF' : `FG: ${launcher.frame_gen_mode}`;
      document.getElementById('chip-version').textContent = `v${launcher.version}`;
      document.getElementById('sidebar-version').textContent = `v${launcher.version} · Windows`;
      const status = document.getElementById('sidebar-status');
      if (launcher.game_running) {
        status.innerHTML = '<span class="dot ok"></span> ' + escapeHtml(t('status.running'));
      } else if (launcher.engine_cli && launcher.dll_present) {
        status.innerHTML = '<span class="dot ok"></span> ' + escapeHtml(t('status.ready'));
      } else {
        status.innerHTML = '<span class="dot err"></span> ' + escapeHtml(t('status.missing'));
      }
    }
    document.documentElement.lang = lang;
  }

  async function refreshLauncher() {
    launcher = await invoke('get_launcher_state');
    updateChrome();
  }

  // ===== TABS =====
  function renderTabs() {
    tabsEl.innerHTML = TABS.map(tab => `
      <button class="tab${tab.id === activeTab ? ' active' : ''}" data-tab="${tab.id}" aria-label="${escapeHtml(t(tab.label))}">
        ${ICONS[tab.icon]} <span>${escapeHtml(t(tab.label))}</span>
      </button>`).join('');
    tabsEl.querySelectorAll('.tab').forEach(btn => btn.addEventListener('click', () => showTab(btn.dataset.tab)));
  }

  async function ensureTabData(id) {
    if (id === 'controls' && !controls) controls = await invoke('get_controls_settings');
    if (id === 'problems') problems = await invoke('get_problems_list');
    if (id === 'runtimes') runtimes = await invoke('get_runtimes_status');
    if (id === 'language') languages = await invoke('get_languages');
    if (id === 'saves') await loadSaves();
    if (id === 'diagnostics') await loadDiagnostics();
  }

  async function showTab(id) {
    stopGamepadPolling();
    activeTab = id;
    document.body.dataset.tab = id;
    tabsEl.querySelectorAll('.tab').forEach(btn => btn.classList.toggle('active', btn.dataset.tab === id));
    try {
      await ensureTabData(id);
    } catch (e) {
      toast(typeof e === 'string' ? e : String(e), 'error');
    }
    if (activeTab !== id) return;
    mainEl.innerHTML = renderTabContent(id);
    attachTabListeners(id);
  }

  function rerender() {
    renderTabs();
    showTab(activeTab);
  }

  function attachTabListeners(id) {
    switch (id) {
      case 'start': attachStartListeners(); break;
      case 'graphics': attachGraphicsListeners(); break;
      case 'controls': attachControlsListeners(); break;
      case 'problems': attachProblemsListeners(); break;
      case 'runtimes': attachRuntimesListeners(); break;
      case 'language': attachLanguageListeners(); break;
      case 'saves': attachSavesListeners(); break;
      case 'diagnostics': attachDiagnosticsListeners(); break;
    }
  }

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
      default: return '<div class="loading">...</div>';
    }
  }

  // ===== START =====
  function renderStartTab() {
    const gamePath = launcher ? launcher.game_path : '';
    const canLaunch = String(gamePath).trim().length > 0 && launcher && launcher.dll_present;
    const vram = gpuInfo
      ? `${gpuInfo.vram_mb} MB <span class="muted">(${gpuInfo.vram_dedicated_mb} + ${gpuInfo.vram_shared_mb} compartida)</span>`
      : '';
    return `
      <div class="tab-content start-tab active">
        <div class="hero-head">
          <div class="hero-kicker"><span class="dot"></span> ${escapeHtml(t('start.kicker'))}</div>
          <h1 class="hero-title">DON <span>POLLO</span></h1>
          <p class="hero-sub">${escapeHtml(t('start.sub'))}</p>
        </div>
        <div class="start-grid">
          <div class="card gpu-card">
            <h2>${escapeHtml(t('start.gpu'))}</h2>
            ${gpuInfo ? `
              <div class="gpu-info">
                <div class="gpu-main">
                  <div class="gpu-name">${escapeHtml(gpuInfo.name)}</div>
                  <div class="gpu-details">
                    <span><strong>${escapeHtml(t('start.vram'))}:</strong> ${vram}</span>
                    <span><strong>${escapeHtml(t('start.driver'))}:</strong> ${escapeHtml(gpuInfo.driver_version || '?')}</span>
                    <span><strong>${escapeHtml(t('start.vendor'))}:</strong> ${escapeHtml(gpuInfo.vendor)}</span>
                  </div>
                </div>
                <div class="recommendations">
                  <div class="rec-item"><span class="rec-label">${escapeHtml(t('start.recConsole'))}</span><span class="rec-value">${escapeHtml(gpuInfo.recommended_console)}</span></div>
                  <div class="rec-item"><span class="rec-label">${escapeHtml(t('start.upscaler'))}</span><span class="rec-value">${escapeHtml(gpuInfo.recommended_upscaler)}</span></div>
                  <div class="rec-item"><span class="rec-label">${escapeHtml(t('start.framegen'))}</span><span class="rec-value">${gpuInfo.recommended_framegen ? 'ON' : 'OFF'}</span></div>
                  <div class="rec-item"><span class="rec-label">${escapeHtml(t('start.backends'))}</span><span class="rec-value">${gpuInfo.installed_backends.length ? escapeHtml(gpuInfo.installed_backends.join(', ')) : escapeHtml(t('start.noBackends'))}</span></div>
                </div>
              </div>` : `<div class="loading">${escapeHtml(t('start.detecting'))}</div>`}
          </div>

          <div class="card game-card">
            <h2>${escapeHtml(t('start.game'))}</h2>
            <div class="game-path">
              <input type="text" id="game-path-input" class="path-input" value="${escapeHtml(gamePath)}" placeholder="${escapeHtml(t('start.gamePlaceholder'))}" readonly>
              <button class="btn btn-secondary" id="browse-game-btn">${ICONS.folder} ${escapeHtml(t('common.browse'))}</button>
            </div>
            <div class="game-actions">
              <button class="btn btn-primary" id="apply-rec-btn" ${!gpuInfo ? 'disabled' : ''}>${ICONS.zap} ${escapeHtml(t('start.applyRec'))}</button>
              <button class="btn btn-success" id="launch-btn" ${canLaunch ? '' : 'disabled'}>${ICONS.play} ${escapeHtml(t('start.launch'))}</button>
              <button class="btn btn-danger" id="stop-btn" ${launcher && launcher.game_running ? '' : 'disabled'}>${escapeHtml(t('start.stop'))}</button>
            </div>
          </div>

          <div class="card quick-links">
            <h2>${escapeHtml(t('start.quick'))}</h2>
            <div class="quick-grid">
              <button class="quick-btn" id="quick-play">${ICONS.play}<span>${escapeHtml(t('start.play'))}</span></button>
              <button class="quick-btn" id="quick-saves">${ICONS.database}<span>${escapeHtml(t('start.saves'))}</span></button>
              <button class="quick-btn" id="quick-diag">${ICONS.activity}<span>${escapeHtml(t('start.diag'))}</span></button>
            </div>
          </div>

          ${renderUpdateCard()}
        </div>
      </div>`;
  }

  function renderUpdateCard() {
    const u = updateInfo;
    let body;
    if (!u) {
      body = `<div class="muted">${escapeHtml(t('update.checking'))}</div>`;
    } else if (u.available) {
      body = `
        <div class="update-available"><strong>${escapeHtml(t('update.available'))}: v${escapeHtml(u.latest)}</strong> <span class="muted">(${escapeHtml(t('update.current'))} v${escapeHtml(u.current)})</span></div>
        ${u.notes ? `<pre class="update-notes">${escapeHtml(String(u.notes).slice(0, 4000))}</pre>` : ''}
        ${u.asset_url
          ? `<button class="btn btn-primary" id="install-update">${escapeHtml(t('update.install'))}</button>`
          : `<div class="muted">${escapeHtml(t('update.noAsset'))}</div>`}`;
    } else {
      body = `<div class="status-installed">✔ ${escapeHtml(t('update.upToDate'))} (v${escapeHtml(u.current)})</div>`;
    }
    return `<div class="card update-card"><h2>${escapeHtml(t('update.title'))}</h2>${body}
      <button class="btn btn-secondary mt-4" id="check-update">${escapeHtml(t('update.check'))}</button></div>`;
  }

  function attachStartListeners() {
    document.getElementById('browse-game-btn').addEventListener('click', async () => {
      try {
        const folder = await invoke('select_game_folder');
        if (!folder) return;
        await call('set_game_path', { path: folder }, t('toast.gamePath'));
        await refreshLauncher();
        showTab('start');
      } catch (_) { /* already reported */ }
    });
    document.getElementById('apply-rec-btn').addEventListener('click', async () => {
      try {
        await call('apply_recommended_settings');
        graphics = await invoke('get_graphics_settings');
        await refreshLauncher();
        showTab('graphics');
      } catch (_) { /* reported */ }
    });
    document.getElementById('launch-btn').addEventListener('click', async () => {
      if (!launcher || !launcher.game_path) { toast(t('start.selectFirst'), 'warn'); return; }
      const btn = document.getElementById('launch-btn');
      btn.disabled = true;
      try {
        await call('launch_game', undefined, t('toast.launched'));
        setTimeout(async () => { await refreshLauncher(); showTab('start'); }, 1500);
      } catch (_) {
        btn.disabled = false;
      }
    });
    document.getElementById('stop-btn').addEventListener('click', async () => {
      try {
        const killed = await call('stop_game');
        toast(killed ? t('toast.stopped') : t('toast.notRunning'), killed ? 'ok' : 'warn');
        await refreshLauncher();
        showTab('start');
      } catch (_) { /* reported */ }
    });
    document.getElementById('quick-play').addEventListener('click', () => document.getElementById('launch-btn').click());
    document.getElementById('quick-saves').addEventListener('click', async () => { await loadSaves(); showTab('saves'); });
    document.getElementById('quick-diag').addEventListener('click', async () => { await loadDiagnostics(); showTab('diagnostics'); });

    const checkBtn = document.getElementById('check-update');
    if (checkBtn) checkBtn.addEventListener('click', () => checkUpdates(false));
    const installBtn = document.getElementById('install-update');
    if (installBtn) installBtn.addEventListener('click', async () => {
      installBtn.disabled = true;
      installBtn.textContent = t('update.installing');
      try {
        const msg = await call('install_update', { assetUrl: updateInfo.asset_url, assetName: updateInfo.asset_name });
        toast(msg, 'ok');
      } catch (_) {
        installBtn.disabled = false;
        installBtn.textContent = t('update.install');
      }
    });
  }

  // ===== GRAPHICS =====
  function renderGraphicsTab() {
    if (!graphics) return '<div class="loading">...</div>';
    const resList = resolutions.length ? resolutions : [[3840,2160],[2560,1440],[1920,1080],[1600,900],[1366,768],[1280,720]];
    const resOptions = resList.map(([w, h]) => `<option value="${w}x${h}"${graphics.resolution[0] === w && graphics.resolution[1] === h ? ' selected' : ''}>${w}x${h}</option>`).join('');
    const upscalers = ['auto', 'dlss', 'fsr', 'xess', 'none'];
    const upOptions = upscalers.map(u => `<option value="${u}"${graphics.upscaler === u ? ' selected' : ''}>${u.toUpperCase()}</option>`).join('');
    const fgModes = ['off', '2x', '3x', '4x'];
    const fgOptions = fgModes.map(m => `<option value="${m}"${graphics.frame_gen_mode === m ? ' selected' : ''}>${m === 'off' ? 'OFF' : m}</option>`).join('');
    const consoles = [['series-s', 'Xbox Series S'], ['series-x', 'Xbox Series X']];
    const consoleOptions = consoles.map(([v, label]) => `<option value="${v}"${graphics.console === v ? ' selected' : ''}>${label}</option>`).join('');
    return `
      <div class="tab-content graphics-tab active">
        <div class="card">
          <h2>${escapeHtml(t('graphics.title'))}</h2>
          <p class="setting-description">${escapeHtml(t('graphics.note'))}</p>
          <div class="setting-grid">
            <div class="setting-item"><label>${escapeHtml(t('graphics.resolution'))}</label><select id="gfx-resolution">${resOptions}</select></div>
            <div class="setting-item"><label>${escapeHtml(t('graphics.console'))}</label><select id="gfx-console">${consoleOptions}</select></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-fullscreen"${graphics.fullscreen ? ' checked' : ''}><span>${escapeHtml(t('graphics.fullscreen'))}</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-vsync"${graphics.vsync ? ' checked' : ''}><span>${escapeHtml(t('graphics.vsync'))}</span></label></div>
            <div class="setting-item"><label>${escapeHtml(t('graphics.fps'))}</label><input type="number" id="gfx-fps-limit" class="input" value="${graphics.fps_limit || 0}" min="0" max="360"></div>
          </div>
        </div>
        <div class="card">
          <h2>${escapeHtml(t('graphics.scaling'))}</h2>
          <div class="setting-grid">
            <div class="setting-item"><label>${escapeHtml(t('graphics.upscaler'))}</label><select id="gfx-upscaler">${upOptions}</select></div>
            <div class="setting-item"><label>${escapeHtml(t('graphics.fg'))}</label><select id="gfx-frame-gen">${fgOptions}</select></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-reflex"${graphics.reflex ? ' checked' : ''}><span>${escapeHtml(t('graphics.reflex'))}</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-hdr"${graphics.hdr ? ' checked' : ''}><span>${escapeHtml(t('graphics.hdr'))}</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-ultrawide"${graphics.ultrawide ? ' checked' : ''}><span>${escapeHtml(t('graphics.ultrawide'))}</span></label></div>
          </div>
        </div>
        <div class="card">
          <h2>${escapeHtml(t('graphics.advanced'))}</h2>
          <p class="setting-description">${escapeHtml(t('graphics.advancedNote'))}</p>
          <div class="setting-grid">
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-frame-warp"${graphics.frame_warp ? ' checked' : ''}><span>${escapeHtml(t('graphics.frameWarp'))}</span></label></div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-frame-warp-fg"${graphics.frame_warp_with_fg ? ' checked' : ''}><span>${escapeHtml(t('graphics.frameWarpWithFg'))}</span></label></div>
            <div class="setting-item">
              <label>${escapeHtml(t('graphics.frameWarpReach'))}: <span id="frame-warp-reach-val">${Number(graphics.frame_warp_reach).toFixed(1)}°</span></label>
              <input type="range" id="gfx-frame-warp-reach" min="0.5" max="15" step="0.1" value="${graphics.frame_warp_reach}">
            </div>
            <div class="setting-item"><label class="toggle-label"><input type="checkbox" id="gfx-neural-rendering"${graphics.neural_rendering ? ' checked' : ''}><span>${escapeHtml(t('graphics.neuralRendering'))}</span></label></div>
          </div>
        </div>
      </div>`;
  }

  function attachGraphicsListeners() {
    const reach = document.getElementById('gfx-frame-warp-reach');
    if (reach) {
      reach.addEventListener('input', () => {
        document.getElementById('frame-warp-reach-val').textContent = Number(reach.value).toFixed(1) + '°';
      });
    }
    const mapping = {
      'gfx-resolution': v => { const [w, h] = v.split('x').map(Number); return { resolution: [w, h] }; },
      'gfx-console': v => ({ console: v }),
      'gfx-fullscreen': v => ({ fullscreen: v }),
      'gfx-vsync': v => ({ vsync: v }),
      'gfx-fps-limit': v => ({ fps_limit: parseInt(v) || 0 }),
      'gfx-upscaler': v => ({ upscaler: v }),
      'gfx-frame-gen': v => ({ frame_gen_mode: v }),
      'gfx-reflex': v => ({ reflex: v }),
      'gfx-hdr': v => ({ hdr: v }),
      'gfx-ultrawide': v => ({ ultrawide: v }),
      'gfx-frame-warp': v => ({ frame_warp: v }),
      'gfx-frame-warp-fg': v => ({ frame_warp_with_fg: v }),
      'gfx-neural-rendering': v => ({ neural_rendering: v }),
      'gfx-frame-warp-reach': v => ({ frame_warp_reach: parseFloat(v) }),
    };
    Object.entries(mapping).forEach(([id, mapper]) => {
      const el = document.getElementById(id);
      if (!el) return;
      el.addEventListener('change', async () => {
        const value = el.type === 'checkbox' ? el.checked : el.value;
        try {
          await call('update_graphics_settings', { req: mapper(value) }, t('toast.saved'));
          graphics = await invoke('get_graphics_settings');
          await refreshLauncher();
        } catch (_) { /* reported */ }
      });
    });
  }

  // ===== CONTROLS =====
  function renderControlsTab() {
    if (!controls) return '<div class="loading">...</div>';
    return `
      <div class="tab-content controls-tab active">
        <div class="card">
          <h2>${escapeHtml(t('controls.title'))}</h2>
          <p class="setting-description">${escapeHtml(t('controls.note'))}</p>
          <div class="setting-grid">
            <div class="setting-item">
              <label>${escapeHtml(t('controls.deadzone'))}: <span id="deadzone-val">${Number(controls.controller_deadzone).toFixed(2)}</span></label>
              <input type="range" id="deadzone" min="0" max="0.5" step="0.01" value="${controls.controller_deadzone}">
            </div>
            <div class="setting-item">
              <label class="toggle-label"><input type="checkbox" id="invert-y"${controls.mouse_invert_y ? ' checked' : ''}><span>${escapeHtml(t('controls.invertY'))}</span></label>
            </div>
          </div>
        </div>
        <div class="card">
          <h2>${escapeHtml(t('controls.pads'))}</h2>
          <div id="gamepads" class="gamepads"><div class="loading">...</div></div>
        </div>
      </div>`;
  }

  function attachControlsListeners() {
    const deadzone = document.getElementById('deadzone');
    deadzone.addEventListener('input', () => { document.getElementById('deadzone-val').textContent = Number(deadzone.value).toFixed(2); });
    deadzone.addEventListener('change', async () => {
      try { await call('update_controls_settings', { req: { controller_deadzone: parseFloat(deadzone.value) } }, t('toast.saved')); controls.controller_deadzone = parseFloat(deadzone.value); } catch (_) {}
    });
    const invert = document.getElementById('invert-y');
    invert.addEventListener('change', async () => {
      try { await call('update_controls_settings', { req: { mouse_invert_y: invert.checked } }, t('toast.saved')); controls.mouse_invert_y = invert.checked; } catch (_) {}
    });
    startGamepadPolling();
  }

  function startGamepadPolling() {
    stopGamepadPolling();
    const tick = async () => {
      if (activeTab !== 'controls') return;
      try {
        const pads = await invoke('get_gamepads');
        renderGamepads(pads);
      } catch (_) { /* ignore */ }
    };
    tick();
    gamepadTimer = setInterval(tick, 250);
  }
  function stopGamepadPolling() {
    if (gamepadTimer) clearInterval(gamepadTimer);
    gamepadTimer = null;
  }
  function renderGamepads(pads) {
    const el = document.getElementById('gamepads');
    if (!el) return;
    const connected = (pads || []).filter(p => p.connected);
    if (!connected.length) { el.innerHTML = `<div class="muted">${escapeHtml(t('controls.noPad'))}</div>`; return; }
    el.innerHTML = connected.map(p => `
      <div class="gamepad">
        <div class="gamepad-head"><strong>#${p.index}</strong> <span class="status-installed">${escapeHtml(t('controls.connected'))}</span></div>
        <div class="gamepad-buttons">${p.buttons.map(b => `<span class="pad-btn">${escapeHtml(b)}</span>`).join('') || '<span class="muted">-</span>'}</div>
        <div class="axis-row"><span>${escapeHtml(t('controls.leftStick'))}</span><div class="axis"><div class="axis-dot" style="left:${50 + p.left_x * 45}%;top:${50 - p.left_y * 45}%"></div></div></div>
        <div class="axis-row"><span>${escapeHtml(t('controls.rightStick'))}</span><div class="axis"><div class="axis-dot" style="left:${50 + p.right_x * 45}%;top:${50 - p.right_y * 45}%"></div></div></div>
        <div class="axis-row"><span>${escapeHtml(t('controls.triggers'))}</span><div class="trigger-bar"><div style="width:${Math.round(p.left_trigger / 255 * 100)}%"></div><div style="width:${Math.round(p.right_trigger / 255 * 100)}%"></div></div></div>
      </div>`).join('');
  }

  // ===== PROBLEMS =====
  function renderProblemsTab() {
    if (!problems.length) return `<div class="card"><h2>${escapeHtml(t('problems.title'))}</h2><div class="loading">${escapeHtml(t('problems.checking'))}</div></div>`;
    const badge = s => `<span class="badge badge-${escapeHtml(s)}">${escapeHtml(t('common.' + (s === 'ok' ? 'ok' : s === 'warn' ? 'warn' : s === 'error' ? 'error' : 'info')))}</span>`;
    return `
      <div class="tab-content problems-tab active">
        <div class="card">
          <h2>${escapeHtml(t('problems.title'))}</h2>
          <p class="setting-description">${escapeHtml(t('problems.sub'))}</p>
          <div class="problems-list">
            ${problems.map(p => `
              <div class="problem-item${p.is_expert ? ' expert' : ''}${p.auto_applied ? ' auto' : ''}" data-id="${escapeHtml(p.id)}">
                <div class="problem-info">
                  <h3>${escapeHtml(p.title)} ${badge(p.status)}</h3>
                  <p>${escapeHtml(p.description)}</p>
                  <p class="problem-detail">${escapeHtml(p.detail)}</p>
                  ${p.is_expert ? '<span class="expert-badge">Experto</span>' : ''}
                  ${p.auto_applied ? `<span class="auto-badge">${escapeHtml(t('problems.pending'))}</span>` : ''}
                </div>
                ${p.fix_action ? `<button class="btn btn-primary" data-fix="${escapeHtml(p.id)}">${escapeHtml(p.fix_action)}</button>` : ''}
              </div>`).join('')}
          </div>
          <button class="btn btn-danger mt-4" id="reset-all">${escapeHtml(t('problems.reset'))}</button>
        </div>
      </div>`;
  }

  function attachProblemsListeners() {
    document.querySelectorAll('[data-fix]').forEach(btn => {
      btn.addEventListener('click', async () => {
        btn.disabled = true;
        try {
          const msg = await call('apply_fix', { problemId: btn.dataset.fix });
          toast(msg, 'ok');
          problems = await invoke('get_problems_list');
          showTab('problems');
        } catch (_) { btn.disabled = false; }
      });
    });
    const reset = document.getElementById('reset-all');
    if (reset) reset.addEventListener('click', async () => {
      try {
        await call('reset_to_defaults');
        problems = await invoke('get_problems_list');
        graphics = await invoke('get_graphics_settings');
        await refreshLauncher();
        rerender();
      } catch (_) {}
    });
  }

  // ===== RUNTIMES =====
  function renderRuntimesTab() {
    if (!runtimes.length) return '<div class="loading">...</div>';
    const installedCount = runtimes.filter(rt => rt.installed).length;
    return `
      <div class="tab-content runtimes-tab active">
        <div class="card">
          <h2>${escapeHtml(t('runtimes.title'))}</h2>
          <p class="setting-description">${escapeHtml(t('runtimes.sub'))}</p>
          <p class="setting-description muted">${escapeHtml(t('runtimes.recommendedNote'))}</p>
          <div class="runtime-summary">
            <span class="chip chip-cyan">${installedCount} / ${runtimes.length}</span>
            <span class="muted small">${escapeHtml(t('common.installed'))}</span>
          </div>
          <div class="runtimes-table">
            <table>
              <thead><tr><th>Runtime</th><th>${escapeHtml(t('common.version'))}</th><th>${escapeHtml(t('common.action'))}</th></tr></thead>
              <tbody>
                ${runtimes.map(rt => `
                  <tr>
                    <td><strong>${escapeHtml(rt.name)}</strong><div class="muted small">${escapeHtml(rt.detail)}</div></td>
                    <td>${escapeHtml(rt.version)}</td>
                    <td>
                      ${rt.installed
                        ? `<span class="status-installed">✔ ${escapeHtml(t('common.installed'))}</span><div class="muted small">${escapeHtml(rt.path)}</div>`
                        : `<button class="btn btn-sm btn-primary" data-name="${escapeHtml(rt.id)}">${escapeHtml(t('common.download'))}</button>`}
                    </td>
                  </tr>`).join('')}
              </tbody>
            </table>
          </div>
          <button class="btn btn-secondary mt-4" id="verify-runtimes">${escapeHtml(t('runtimes.verify'))}</button>
          <button class="btn btn-primary mt-4" id="install-recommended-runtimes">${escapeHtml(t('runtimes.recommended'))}</button>
        </div>
      </div>`;
  }

  function attachRuntimesListeners() {
    document.querySelectorAll('.runtimes-table button[data-name]').forEach(btn => {
      btn.addEventListener('click', async () => {
        btn.disabled = true;
        btn.textContent = t('runtimes.downloading');
        try {
          await call('download_runtime', { id: btn.dataset.name }, t('runtimes.hash'));
          runtimes = await invoke('get_runtimes_status');
          gpuInfo = await invoke('get_gpu_info');
          showTab('runtimes');
        } catch (_) { btn.disabled = false; btn.textContent = t('common.download'); }
      });
    });
    document.getElementById('verify-runtimes').addEventListener('click', async () => {
      try { runtimes = await call('verify_runtimes'); showTab('runtimes'); } catch (_) {}
    });
    const recommended = document.getElementById('install-recommended-runtimes');
    if (recommended) recommended.addEventListener('click', async () => {
      recommended.disabled = true;
      recommended.textContent = t('runtimes.downloading');
      try {
        const message = await call('install_recommended_runtimes');
        toast(message, 'ok');
        runtimes = await invoke('get_runtimes_status');
        gpuInfo = await invoke('get_gpu_info');
        showTab('runtimes');
      } catch (_) {
        recommended.disabled = false;
        recommended.textContent = t('runtimes.recommended');
      }
    });
  }

  // ===== LANGUAGE =====
  function renderLanguageTab() {
    return `
      <div class="tab-content language-tab active">
        <div class="card">
          <h2>${escapeHtml(t('language.title'))}</h2>
          <p class="setting-description">${escapeHtml(t('language.sub'))}</p>
          <div class="languages-grid">
            ${languages.map(l => `
              <button class="lang-btn${l.code === lang ? ' active' : ''}" data-code="${escapeHtml(l.code)}">
                <span class="lang-native">${escapeHtml(l.native_name)}</span>
                <span class="lang-en">${escapeHtml(l.name)}</span>
              </button>`).join('')}
          </div>
        </div>
      </div>`;
  }

  function attachLanguageListeners() {
    document.querySelectorAll('.lang-btn').forEach(btn => {
      btn.addEventListener('click', async () => {
        try {
          await call('set_language', { code: btn.dataset.code });
          lang = btn.dataset.code;
          launcher.language = lang;
          toast(t('toast.lang'), 'ok');
          rerender();
        } catch (_) {}
      });
    });
  }

  // ===== SAVES =====
  async function loadSaves() {
    saves = await invoke('get_saves_info');
    backups = await invoke('list_backups');
  }

  function renderSavesTab() {
    return `
      <div class="tab-content saves-tab active">
        <div class="card">
          <h2>${escapeHtml(t('saves.title'))}</h2>
          <p class="setting-description">${escapeHtml(t('saves.sub'))}</p>
          ${saves.length ? `
            <table class="simple-table">
              <thead><tr><th>${escapeHtml(t('common.source'))}</th><th>${escapeHtml(t('common.path'))}</th><th>${escapeHtml(t('common.size'))}</th><th>${escapeHtml(t('common.modified'))}</th><th></th></tr></thead>
              <tbody>${saves.map(s => `
                <tr>
                  <td>${escapeHtml(s.source)}</td>
                  <td class="muted small">${escapeHtml(s.path)}</td>
                  <td>${s.size_mb} MB</td>
                  <td>${escapeHtml(s.last_modified)}</td>
                  <td><button class="btn btn-sm btn-primary" data-import="${escapeHtml(s.path)}">${escapeHtml(t('common.import'))}</button></td>
                </tr>`).join('')}</tbody>
            </table>` : `<div class="muted">${escapeHtml(t('saves.noSaves'))}</div>`}
          <button class="btn btn-secondary mt-4" id="backup-saves">${escapeHtml(t('saves.backup'))}</button>
        </div>
        <div class="card">
          <h2>${escapeHtml(t('saves.backups'))}</h2>
          ${backups.length ? backups.map(b => `
            <div class="backup-row">
              <span>${escapeHtml(b.name)}</span>
              <span class="muted">${b.size_mb} MB · ${escapeHtml(b.date)}</span>
              <button class="btn btn-sm btn-secondary" data-restore="${escapeHtml(b.name)}">${escapeHtml(t('common.restore'))}</button>
            </div>`).join('') : `<div class="muted">${escapeHtml(t('saves.noBackups'))}</div>`}
        </div>
      </div>`;
  }

  function attachSavesListeners() {
    document.querySelectorAll('[data-import]').forEach(btn => {
      btn.addEventListener('click', async () => {
        btn.disabled = true;
        try {
          const msg = await call('import_saves', { source: btn.dataset.import });
          toast(msg, 'ok');
          await loadSaves();
          showTab('saves');
        } catch (_) { btn.disabled = false; }
      });
    });
    document.getElementById('backup-saves').addEventListener('click', async () => {
      try {
        await call('backup_saves', undefined, t('saves.backupDone'));
        await loadSaves();
        showTab('saves');
      } catch (_) {}
    });
    document.querySelectorAll('[data-restore]').forEach(btn => {
      btn.addEventListener('click', async () => {
        btn.disabled = true;
        try {
          const msg = await call('restore_backup', { name: btn.dataset.restore });
          toast(msg, 'ok');
          await loadSaves();
          showTab('saves');
        } catch (_) { btn.disabled = false; }
      });
    });
  }

  // ===== DIAGNOSTICS =====
  async function loadDiagnostics() {
    stats = await invoke('get_system_stats');
    try { logLines = await invoke('read_latest_log'); } catch (_) { logLines = []; }
  }

  function renderDiagnosticsTab() {
    const s = stats;
    return `
      <div class="tab-content diagnostics-tab active">
        <div class="card">
          <h2>${escapeHtml(t('diag.stats'))}</h2>
          ${s ? `
            <div class="stat-grid">
              <div class="stat"><span class="stat-label">${escapeHtml(t('diag.cpu'))}</span><span class="stat-value">${escapeHtml(s.cpu_name)}</span><span class="muted">${s.cpu_cores} cores · ${s.cpu_usage.toFixed(1)}%</span></div>
              <div class="stat"><span class="stat-label">${escapeHtml(t('diag.ram'))}</span><span class="stat-value">${(s.ram_used_mb / 1024).toFixed(1)} / ${(s.ram_total_mb / 1024).toFixed(1)} GB</span></div>
              <div class="stat"><span class="stat-label">${escapeHtml(t('diag.gpu'))}</span><span class="stat-value">${escapeHtml(s.gpu_name)}</span><span class="muted">${escapeHtml(s.driver_version)}</span></div>
              <div class="stat"><span class="stat-label">${escapeHtml(t('diag.vram'))}</span><span class="stat-value">${s.gpu_vram_mb} MB</span><span class="muted">${s.vram_dedicated_mb} + ${s.vram_shared_mb} compartida</span></div>
              <div class="stat"><span class="stat-label">${escapeHtml(t('diag.fps'))}</span><span class="stat-value">${s.fps !== null && s.fps !== undefined ? s.fps.toFixed(0) : '-'}</span></div>
            </div>` : '<div class="loading">...</div>'}
          <div class="diag-grid mt-4">
            <button class="diag-btn" id="diag-refresh">${ICONS.activity} ${escapeHtml(t('diag.refreshStats'))}</button>
          </div>
        </div>
        <div class="card">
          <h2>${escapeHtml(t('diag.log'))}</h2>
          <pre class="log-view" id="log-view">${escapeHtml(logLines.length ? logLines.join('\n') : t('diag.noLog'))}</pre>
          <div class="diag-grid mt-4">
            <button class="diag-btn" id="diag-log-refresh">${ICONS.activity} ${escapeHtml(t('diag.refreshLog'))}</button>
            <button class="diag-btn" id="diag-zip">${ICONS.download} ${escapeHtml(t('diag.zip'))}</button>
            <button class="diag-btn" id="diag-shaders">${ICONS.zap} ${escapeHtml(t('diag.shaders'))}</button>
            <button class="diag-btn" id="diag-open-logs">${ICONS.folder} ${escapeHtml(t('diag.openLogs'))}</button>
            <button class="diag-btn" id="diag-open-data">${ICONS.folder} ${escapeHtml(t('diag.openData'))}</button>
          </div>
        </div>
      </div>`;
  }

  function attachDiagnosticsListeners() {
    document.getElementById('diag-refresh').addEventListener('click', async () => {
      try { await loadDiagnostics(); showTab('diagnostics'); } catch (_) {}
    });
    document.getElementById('diag-log-refresh').addEventListener('click', async () => {
      try { logLines = await invoke('read_latest_log'); showTab('diagnostics'); } catch (e) { toast(String(e), 'warn'); }
    });
    document.getElementById('diag-zip').addEventListener('click', async () => {
      try { const path = await call('zip_logs'); toast(`${t('diag.zipDone')}: ${path}`, 'ok'); } catch (_) {}
    });
    document.getElementById('diag-shaders').addEventListener('click', async () => {
      try { const msg = await call('prepare_shaders'); toast(msg || t('diag.shadersDone'), 'ok'); } catch (_) {}
    });
    document.getElementById('diag-open-logs').addEventListener('click', async () => { try { await call('open_logs_folder'); } catch (_) {} });
    document.getElementById('diag-open-data').addEventListener('click', async () => { try { await call('open_data_folder'); } catch (_) {} });
  }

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
})();
