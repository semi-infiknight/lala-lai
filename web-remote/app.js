// Lala Lai web remote client — plain JS, talks JSON over the /ws WebSocket.
(() => {
  const connEl = document.getElementById("conn");
  const listsEl = document.getElementById("lists");
  const cuesEl = document.getElementById("cues");
  const statusEl = document.getElementById("status");
  const metersEl = document.getElementById("meters");
  const transportEl = document.getElementById("transport");

  let state = null;       // last {"type":"state"} payload
  let levels = {};        // cue_id -> level entry
  let selectedList = null;
  let ws = null;

  function connect() {
    const proto = location.protocol === "https:" ? "wss:" : "ws:";
    ws = new WebSocket(`${proto}//${location.host}/ws`);
    ws.onopen = () => {
      connEl.textContent = "connected";
      connEl.className = "conn up";
      ws.send(JSON.stringify({ type: "hello" }));
      ws.send(JSON.stringify({ type: "get_state" }));
    };
    ws.onclose = () => {
      connEl.textContent = "offline — retrying…";
      connEl.className = "conn down";
      setTimeout(connect, 1500);
    };
    ws.onerror = () => ws.close();
    ws.onmessage = (event) => {
      let msg;
      try { msg = JSON.parse(event.data); } catch { return; }
      if (msg.type === "state") { state = msg.state; render(); }
      else if (msg.type === "levels") {
        levels = {};
        for (const c of msg.levels.cues || []) levels[c.cue_id] = c;
        renderMeters();
      } else if (msg.type === "ack") {
        statusEl.textContent = msg.ok
          ? `${msg.action} ✓`
          : `${msg.action} failed: ${msg.error || "?"}`;
        if (msg.ok) ws.send(JSON.stringify({ type: "get_state" }));
      } else if (msg.type === "welcome") {
        statusEl.textContent = `lala-lai ${msg.version}`;
      }
    };
  }

  function send(action, cueId) {
    if (!ws || ws.readyState !== WebSocket.OPEN) return;
    const msg = { type: "action", action };
    if (cueId) msg.cue_id = cueId;
    ws.send(JSON.stringify(msg));
  }

  transportEl.addEventListener("click", (e) => {
    const action = e.target.closest("button")?.dataset.action;
    if (action) send(action);
  });

  function render() {
    if (!state) return;
    if (!selectedList || !state.lists.some((l) => l.id === selectedList)) {
      selectedList = state.active_list_id || state.lists[0]?.id || null;
    }
    listsEl.innerHTML = "";
    for (const list of state.lists) {
      const b = document.createElement("button");
      b.textContent = list.name;
      if (list.id === selectedList) b.className = "active";
      b.onclick = () => { selectedList = list.id; render(); };
      listsEl.appendChild(b);
    }
    renderCues();
  }

  function flatten(cues, depth) {
    const rows = [];
    for (const cue of cues || []) {
      rows.push({ cue, depth });
      if (cue.children?.length) rows.push(...flatten(cue.children, depth + 1));
    }
    return rows;
  }

  function renderCues() {
    const active = state.lists.find((l) => l.id === selectedList);
    cuesEl.innerHTML = "";
    if (!active) return;
    for (const { cue, depth } of flatten(state.cues, 0)) {
      const row = document.createElement("div");
      row.className = "row" + (cue.state === "running" ? " running" : cue.state === "paused" ? " paused" : "")
        + (state.playhead_id === cue.id ? " standby" : "");
      row.style.paddingLeft = `${12 + depth * 16}px`;
      row.dataset.cueId = cue.id;

      const num = document.createElement("span");
      num.className = "num";
      num.textContent = cue.number || "";
      row.appendChild(num);

      const name = document.createElement("span");
      name.className = "name";
      name.textContent = cue.name || "(untitled)";
      row.appendChild(name);

      const meter = document.createElement("span");
      meter.className = "meter";
      meter.innerHTML = "<i><b></b></i><i><b></b></i>";
      row.appendChild(meter);

      const st = document.createElement("span");
      st.className = "state";
      st.textContent = state.playhead_id === cue.id ? "STANDBY" : (cue.state || "").toUpperCase();
      row.appendChild(st);

      const go = document.createElement("button");
      go.className = "mini";
      go.textContent = "GO";
      go.title = "Start this cue (addressed GO)";
      go.onclick = (e) => { e.stopPropagation(); send("go_cue", cue.id); };
      row.appendChild(go);

      const stop = document.createElement("button");
      stop.className = "mini";
      stop.textContent = "■";
      stop.title = "Stop this cue";
      stop.onclick = (e) => { e.stopPropagation(); send("stop_cue", cue.id); };
      row.appendChild(stop);

      const aud = document.createElement("button");
      aud.className = "mini";
      aud.textContent = "♪";
      aud.title = "Audition on the audition output";
      aud.onclick = (e) => { e.stopPropagation(); send("audition", cue.id); };
      row.appendChild(aud);

      row.onclick = () => send("select", cue.id);
      row.ondblclick = () => send("go_cue", cue.id);
      cuesEl.appendChild(row);
    }
    renderMeters();
  }

  function renderMeters() {
    for (const row of cuesEl.querySelectorAll(".row")) {
      const lv = levels[row.dataset.cueId];
      const bars = row.querySelectorAll(".meter i b");
      if (!lv || bars.length < 2) continue;
      const fill = (db) => Math.max(0, Math.min(1, (db + 60) / 60)) * 100;
      const color = (db) => (db > -3 ? "#ef4444" : db > -18 ? "#facc15" : "#22c55e");
      bars[0].style.height = `${fill(lv.rms_db_l)}%`;
      bars[0].style.background = color(lv.rms_db_l);
      bars[1].style.height = `${fill(lv.rms_db_r)}%`;
      bars[1].style.background = color(lv.rms_db_r);
    }
  }

  // --- Stage monitor: MJPEG stream of a video output over plain HTTP ---
  const stageTab = document.getElementById("tab-stage");
  const stageEl = document.getElementById("stage");
  const stageSelect = document.getElementById("stage-output");
  const stageImg = document.getElementById("stage-img");
  const stageStatus = document.getElementById("stage-status");
  let stageOn = false;

  function setStage(on) {
    stageOn = on;
    stageTab.classList.toggle("active", on);
    stageEl.hidden = !on;
    cuesEl.style.display = on ? "none" : "";
    if (on) loadOutputs();
    else { stageImg.removeAttribute("src"); stageStatus.textContent = ""; }
  }

  async function loadOutputs() {
    try {
      const rows = await (await fetch("/api/outputs")).json();
      stageSelect.innerHTML = "";
      for (const o of rows) {
        const opt = document.createElement("option");
        opt.value = o.id;
        opt.textContent = o.name + (o.visible ? "" : " (window hidden)");
        stageSelect.appendChild(opt);
      }
      if (rows.length) selectOutput(rows[0].id);
      else stageStatus.textContent = "No video outputs configured";
    } catch {
      stageStatus.textContent = "outputs unavailable";
    }
  }

  function selectOutput(id) {
    stageStatus.textContent = "streaming…";
    stageImg.src = `/stage.mjpeg?output=${encodeURIComponent(id)}&quality=75`;
  }

  stageTab.onclick = () => setStage(!stageOn);
  stageSelect.onchange = () => selectOutput(stageSelect.value);
  stageImg.onerror = () => { stageStatus.textContent = "stream ended — pick the output again to retry"; };

  connect();
})();
