const trace = window.SIM_TRACE ?? { ticks: [] };
const stage = document.querySelector("#stage");
const graphLinks = document.querySelector("#graphLinks");
const nodes = new Map(
  [...document.querySelectorAll("[data-node]")].map((element) => [
    element.dataset.node,
    element,
  ]),
);

const timeline = trace.ticks.flatMap((tick) => tick.events);
const tickLabel = document.querySelector("#tickLabel");
const phaseLabel = document.querySelector("#phaseLabel");
const queryCount = document.querySelector("#queryCount");
const responseCount = document.querySelector("#responseCount");
const queryBubble = document.querySelector("#queryBubble");
const responseBubble = document.querySelector("#responseBubble");
const queryItems = document.querySelector("#queryItems");
const responseItems = document.querySelector("#responseItems");
const packetLabel = document.querySelector("#packetLabel");
const packetDetail = document.querySelector("#packetDetail");
const eventLog = document.querySelector("#eventLog");
const tickTimeline = document.querySelector("#tickTimeline");
const timelineTick = document.querySelector("#timelineTick");
const playPause = document.querySelector("#playPause");
const restart = document.querySelector("#restart");
const speed = document.querySelector("#speed");

let cursor = 0;
let playing = true;
let timer = 0;
let animationFrames = [];
let linkPaths = new Map();

function centerOf(nodeName) {
  const element = nodes.get(nodeName);
  const stageRect = stage.getBoundingClientRect();
  const rect = element.getBoundingClientRect();
  return {
    x: rect.left - stageRect.left + rect.width / 2,
    y: rect.top - stageRect.top + rect.height / 2,
  };
}

function connectionKey(from, to) {
  return `${from}->${to}`;
}

function hashSign(value) {
  let hash = 0;
  for (let index = 0; index < value.length; index += 1) {
    hash = (hash * 31 + value.charCodeAt(index)) >>> 0;
  }
  return hash % 2 === 0 ? 1 : -1;
}

function clamp(value, min, max) {
  return Math.max(min, Math.min(max, value));
}

function buildCurve(from, to) {
  const start = centerOf(from);
  const end = centerOf(to);
  const dx = end.x - start.x;
  const dy = end.y - start.y;
  const length = Math.hypot(dx, dy) || 1;
  const normal = { x: -dy / length, y: dx / length };
  const bend = clamp(length * 0.12, 18, 58) * hashSign(connectionKey(from, to));
  const control = {
    x: start.x + dx * 0.5 + normal.x * bend,
    y: start.y + dy * 0.5 + normal.y * bend,
  };
  return { start, control, end };
}

function bezierPoint(curve, progress) {
  const t = progress;
  const inv = 1 - t;
  return {
    x: inv * inv * curve.start.x + 2 * inv * t * curve.control.x + t * t * curve.end.x,
    y: inv * inv * curve.start.y + 2 * inv * t * curve.control.y + t * t * curve.end.y,
  };
}

function pathData(curve) {
  return `M ${curve.start.x} ${curve.start.y} Q ${curve.control.x} ${curve.control.y} ${curve.end.x} ${curve.end.y}`;
}

function uniqueConnections() {
  const seen = new Set();
  const connections = [];
  for (const event of timeline) {
    const key = connectionKey(event.from, event.to);
    if (seen.has(key)) continue;
    seen.add(key);
    connections.push({ key, from: event.from, to: event.to });
  }
  return connections;
}

function drawGraphLinks() {
  graphLinks.replaceChildren();
  linkPaths = new Map();
  graphLinks.setAttribute("viewBox", `0 0 ${stage.clientWidth} ${stage.clientHeight}`);

  for (const connection of uniqueConnections()) {
    const curve = buildCurve(connection.from, connection.to);
    linkPaths.set(connection.key, curve);

    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute("class", "graph-link");
    path.setAttribute("data-link", connection.key);
    path.setAttribute("d", pathData(curve));
    graphLinks.appendChild(path);

    const labelPoint = bezierPoint(curve, 0.5);
    const label = document.createElementNS("http://www.w3.org/2000/svg", "text");
    label.setAttribute("class", "graph-link-label");
    label.setAttribute("x", labelPoint.x);
    label.setAttribute("y", labelPoint.y);
    label.textContent = "packet";
    graphLinks.appendChild(label);
  }
}

function setActiveLink(event) {
  graphLinks.querySelectorAll(".graph-link.active").forEach((path) => {
    path.classList.remove("active");
  });
  const activeKey = connectionKey(event.from, event.to);
  const path = [...graphLinks.querySelectorAll(".graph-link")].find(
    (candidate) => candidate.dataset.link === activeKey,
  );
  if (path) path.classList.add("active");
}

function eventDuration() {
  return Math.round(1400 / Number(speed.value));
}

function updateCounters(event) {
  tickLabel.textContent = String(event.tick);
  phaseLabel.textContent = event.phase;
  const queryQueue = queueByName(event, "QueryQueue");
  const responseQueue = queueByName(event, "ResponseQueue");
  queryCount.textContent = String(queryQueue.packets.length);
  responseCount.textContent = String(responseQueue.packets.length);
  queryBubble.textContent = String(queryQueue.packets.length);
  responseBubble.textContent = String(responseQueue.packets.length);
  packetLabel.textContent = event.label;
  packetDetail.textContent = event.detail;
  renderQueueItems(queryItems, queryQueue.packets, "query");
  renderQueueItems(responseItems, responseQueue.packets, "response");
  renderTimeline(event);
}

function queueByName(event, name) {
  return (event.queues ?? []).find((queue) => queue.name === name) ?? {
    name,
    packets: [],
  };
}

function shortPacketLabel(value) {
  const label = typeof value === "string"
    ? value
    : `${value.label} ${value.detail}`;
  return label
    .replace("NavigationQuery", "NavQuery")
    .replace("NavigationPacket", "NavPacket")
    .replace(" destination=", " dest=")
    .replace(" confidence=", " conf=")
    .replace(" observed=", " obs=");
}

function renderQueueItems(container, items, kind) {
  container.replaceChildren();
  if (items.length === 0) {
    const empty = document.createElement("div");
    empty.className = "queue-empty";
    empty.textContent = "empty";
    container.appendChild(empty);
    return;
  }

  for (const item of items.slice(0, 3)) {
    const token = document.createElement("div");
    const packetKind = typeof item === "string" ? kind : item.kind;
    token.className = `queue-token ${kind} ${packetKind}`;
    token.textContent = shortPacketLabel(item);
    token.title = typeof item === "string" ? item : item.detail;
    container.appendChild(token);
  }

  if (items.length > 3) {
    const overflow = document.createElement("div");
    overflow.className = `queue-token ${kind}`;
    overflow.textContent = `+${items.length - 3} more`;
    container.appendChild(overflow);
  }
}

function renderTimeline(activeEvent) {
  timelineTick.textContent = `t${activeEvent.tick}`;
  tickTimeline.replaceChildren();
  const tickTrace = trace.ticks.find((tick) => tick.tick === activeEvent.tick);
  if (!tickTrace) return;

  for (const event of tickTrace.events) {
    const step = document.createElement("div");
    step.className = event === activeEvent ? "timeline-step active" : "timeline-step";
    step.textContent = event.phase;

    const label = document.createElement("small");
    label.textContent = event.label;
    step.appendChild(label);
    tickTimeline.appendChild(step);
  }
}

function appendLog(event) {
  const item = document.createElement("li");
  item.textContent = `t${event.tick} ${event.phase}: ${event.label}`;
  eventLog.prepend(item);
  while (eventLog.children.length > 10) {
    eventLog.lastElementChild.remove();
  }
}

function animateEvent(event) {
  updateCounters(event);
  appendLog(event);
  setActiveLink(event);

  const curve = linkPaths.get(connectionKey(event.from, event.to)) ?? buildCurve(event.from, event.to);
  const particle = document.createElement("div");
  particle.className = `packet ${event.phase}`;
  const start = bezierPoint(curve, 0);
  particle.style.left = `${start.x}px`;
  particle.style.top = `${start.y}px`;
  stage.appendChild(particle);

  const duration = eventDuration();
  const startedAt = performance.now();
  const animate = (now) => {
    const rawProgress = clamp((now - startedAt) / duration, 0, 1);
    const eased = rawProgress < 0.5
      ? 2 * rawProgress * rawProgress
      : 1 - Math.pow(-2 * rawProgress + 2, 2) / 2;
    const point = bezierPoint(curve, eased);
    particle.style.left = `${point.x}px`;
    particle.style.top = `${point.y}px`;
    if (rawProgress < 1) {
      animationFrames.push(requestAnimationFrame(animate));
    }
  };
  animationFrames.push(requestAnimationFrame(animate));

  window.setTimeout(() => {
    particle.remove();
  }, duration + 180);
}

function step() {
  if (!playing || timeline.length === 0) return;
  animateEvent(timeline[cursor]);
  cursor = (cursor + 1) % timeline.length;
  timer = window.setTimeout(step, eventDuration() + 280);
}

function reset() {
  window.clearTimeout(timer);
  for (const frame of animationFrames) cancelAnimationFrame(frame);
  animationFrames = [];
  cursor = 0;
  eventLog.replaceChildren();
  document.querySelectorAll(".packet").forEach((particle) => particle.remove());
  drawGraphLinks();
  if (timeline[0]) updateCounters(timeline[0]);
  if (playing) timer = window.setTimeout(step, 350);
}

playPause.addEventListener("click", () => {
  playing = !playing;
  playPause.textContent = playing ? "Pause" : "Play";
  if (playing) step();
  else window.clearTimeout(timer);
});

restart.addEventListener("click", reset);
speed.addEventListener("input", () => {
  if (!playing) return;
  window.clearTimeout(timer);
  timer = window.setTimeout(step, 180);
});

window.addEventListener("resize", () => {
  drawGraphLinks();
});

reset();
