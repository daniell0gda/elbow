(() => {
  'use strict';

  const viewer = document.querySelector('.viewer');
  const stage = viewer && viewer.querySelector('.viewer-stage');
  const svg = stage && stage.querySelector('svg');
  if (!svg || !svg.viewBox.baseVal) {
    return;
  }
  const tools = viewer.querySelector('.viewer-tools');
  const tip = viewer.querySelector('.viewer-tip');
  const links = JSON.parse(document.getElementById('elbow-links').textContent);

  const ZOOM_STEP = 1.25;
  const MAX_ZOOM = 8;
  const MIN_ZOOM = 0.5;
  const DRAG_THRESHOLD = 4;
  const TIP_OFFSET = 14;

  const nodes = new Map(links.nodes.map((node) => [node.id, node]));
  const edges = new Map(links.edges.map((edge) => [edge.id, edge]));
  const groups = new Map(links.groups.map((group) => [group.id, group]));
  const elements = new Map();
  svg.querySelectorAll('[data-id]').forEach((element) => {
    if (!elements.has(element.dataset.id)) {
      elements.set(element.dataset.id, element);
    }
  });

  const home = (({ x, y, width, height }) => ({ x, y, width, height }))(svg.viewBox.baseVal);
  let box = { ...home };
  let drag = null;
  let focused = null;

  const clamp = (value, low, high) => Math.min(high, Math.max(low, value));
  const nodeName = (id) => (nodes.has(id) ? nodes.get(id).label : id);
  const edgesTouching = (id) => links.edges.filter((edge) => edge.source === id || edge.target === id);

  function showBox() {
    svg.setAttribute('viewBox', `${box.x} ${box.y} ${box.width} ${box.height}`);
  }

  function toDiagram(clientX, clientY) {
    return new DOMPoint(clientX, clientY).matrixTransform(svg.getScreenCTM().inverse());
  }

  function zoom(factor, centre) {
    const width = clamp(box.width / factor, home.width / MAX_ZOOM, home.width / MIN_ZOOM);
    const scale = width / box.width;
    const at = centre || { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    box = { x: at.x - (at.x - box.x) * scale, y: at.y - (at.y - box.y) * scale, width, height: box.height * scale };
    showBox();
  }

  function fit() {
    box = { ...home };
    showBox();
  }

  function boundsInDiagram(element) {
    const box = element.getBBox();
    const matrix = svg.getScreenCTM().inverse().multiply(element.getScreenCTM());
    const corner = new DOMPoint(box.x, box.y).matrixTransform(matrix);
    const far = new DOMPoint(box.x + box.width, box.y + box.height).matrixTransform(matrix);
    return { x: corner.x, y: corner.y, width: far.x - corner.x, height: far.y - corner.y };
  }

  function bringIntoView(element) {
    const bounds = boundsInDiagram(element);
    const outside = bounds.x < box.x || bounds.y < box.y
      || bounds.x + bounds.width > box.x + box.width || bounds.y + bounds.height > box.y + box.height;
    if (outside) {
      box = { ...box, x: bounds.x + bounds.width / 2 - box.width / 2, y: bounds.y + bounds.height / 2 - box.height / 2 };
      showBox();
    }
  }

  function describe(id) {
    if (nodes.has(id)) {
      const node = nodes.get(id);
      return { title: node.label, detail: node.sublabel || '' };
    }
    if (edges.has(id)) {
      const edge = edges.get(id);
      const route = `${nodeName(edge.source)} → ${nodeName(edge.target)}`;
      return edge.label ? { title: edge.label, detail: route } : { title: route, detail: '' };
    }
    if (groups.has(id)) {
      const group = groups.get(id);
      return { title: group.label || id, detail: group.members.map(nodeName).join(', ') };
    }
    return { title: id, detail: '' };
  }

  function neighbourhood(id) {
    if (nodes.has(id)) {
      return [id, ...edgesTouching(id).flatMap((edge) => [edge.id, edge.source, edge.target])];
    }
    if (edges.has(id)) {
      const edge = edges.get(id);
      return [id, edge.source, edge.target];
    }
    if (groups.has(id)) {
      return [id, ...groups.get(id).members];
    }
    return [id];
  }

  function removeClass(name) {
    svg.querySelectorAll(`.${name}`).forEach((element) => element.classList.remove(name));
  }

  function clearFocus() {
    focused = null;
    removeClass('is-focused');
    removeClass('is-active');
    svg.classList.remove('has-focus');
    elements.forEach((element) => element.setAttribute('aria-pressed', 'false'));
  }

  function setFocus(id) {
    clearFocus();
    focused = id;
    neighbourhood(id).forEach((member) => elements.get(member)?.classList.add('is-focused'));
    elements.get(id)?.classList.add('is-active');
    elements.get(id)?.setAttribute('aria-pressed', 'true');
    svg.classList.add('has-focus');
  }

  function toggleFocus(id) {
    if (focused === id) {
      clearFocus();
    } else {
      setFocus(id);
    }
  }

  function highlight(id) {
    const linked = nodes.has(id) ? edgesTouching(id).map((edge) => edge.id) : [id];
    const drawn = linked.map((edgeId) => elements.get(edgeId)).filter((element) => element?.classList.contains('sk-edge'));
    drawn.forEach((element) => element.classList.add('is-linked'));
    svg.classList.toggle('is-hovering', drawn.length > 0);
  }

  function unhighlight() {
    removeClass('is-linked');
    svg.classList.remove('is-hovering');
  }

  function placeTip(left, top) {
    const frame = viewer.getBoundingClientRect();
    const x = clamp(left - frame.left, 0, Math.max(0, frame.width - tip.offsetWidth));
    tip.style.left = `${x}px`;
    tip.style.top = `${top - frame.top}px`;
  }

  function showTip(id) {
    const { title, detail } = describe(id);
    const heading = document.createElement('strong');
    heading.textContent = title;
    tip.replaceChildren(heading);
    if (detail) {
      const line = document.createElement('span');
      line.textContent = detail;
      tip.append(line);
    }
    tip.hidden = false;
  }

  function hideTip() {
    tip.hidden = true;
  }

  function enter(element) {
    highlight(element.dataset.id);
    showTip(element.dataset.id);
  }

  function leave() {
    unhighlight();
    hideTip();
  }

  function prepare(element) {
    const { title, detail } = describe(element.dataset.id);
    element.setAttribute('tabindex', '0');
    element.setAttribute('role', 'button');
    element.setAttribute('aria-pressed', 'false');
    element.setAttribute('aria-label', detail ? `${title}: ${detail}` : title);
  }

  stage.addEventListener('pointerdown', (event) => {
    if (event.button === 0) {
      drag = { x: event.clientX, y: event.clientY, from: { ...box }, scale: svg.getScreenCTM().a, pointer: event.pointerId, moved: false };
    }
  });

  stage.addEventListener('pointermove', (event) => {
    if (drag) {
      const dx = event.clientX - drag.x;
      const dy = event.clientY - drag.y;
      if (!drag.moved && Math.hypot(dx, dy) < DRAG_THRESHOLD) {
        return;
      }
      if (!drag.moved) {
        drag.moved = true;
        stage.setPointerCapture(drag.pointer);
        stage.classList.add('is-panning');
        leave();
      }
      box = { ...drag.from, x: drag.from.x - dx / drag.scale, y: drag.from.y - dy / drag.scale };
      showBox();
      return;
    }
    if (!tip.hidden) {
      placeTip(event.clientX + TIP_OFFSET, event.clientY + TIP_OFFSET);
    }
  });

  function endDrag() {
    stage.classList.remove('is-panning');
    setTimeout(() => {
      drag = null;
    });
  }

  stage.addEventListener('pointerup', endDrag);
  stage.addEventListener('pointercancel', endDrag);

  stage.addEventListener('click', (event) => {
    if (drag?.moved) {
      return;
    }
    const element = event.target.closest('[data-id]');
    if (element) {
      toggleFocus(element.dataset.id);
    } else {
      clearFocus();
    }
  });

  svg.addEventListener('pointerover', (event) => {
    const element = event.target.closest('[data-id]');
    if (element && !drag?.moved) {
      enter(element);
      placeTip(event.clientX + TIP_OFFSET, event.clientY + TIP_OFFSET);
    }
  });

  svg.addEventListener('pointerout', (event) => {
    const element = event.target.closest('[data-id]');
    if (element && !element.contains(event.relatedTarget)) {
      leave();
    }
  });

  svg.addEventListener('focusin', (event) => {
    const element = event.target.closest('[data-id]');
    if (element) {
      bringIntoView(element);
      enter(element);
      const bounds = element.getBoundingClientRect();
      placeTip(bounds.left, bounds.bottom + TIP_OFFSET / 2);
    }
  });

  svg.addEventListener('focusout', leave);

  stage.addEventListener('wheel', (event) => {
    event.preventDefault();
    const lines = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 40 : 1;
    zoom(Math.exp(-event.deltaY * lines * 0.002), toDiagram(event.clientX, event.clientY));
  }, { passive: false });

  const keys = {
    '+': () => zoom(ZOOM_STEP),
    '=': () => zoom(ZOOM_STEP),
    '-': () => zoom(1 / ZOOM_STEP),
    '0': fit,
    Escape: () => {
      clearFocus();
      hideTip();
    },
  };

  viewer.addEventListener('keydown', (event) => {
    const element = event.target.closest && event.target.closest('[data-id]');
    if (element && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      toggleFocus(element.dataset.id);
      return;
    }
    if (keys[event.key] && !event.ctrlKey && !event.metaKey && !event.altKey) {
      event.preventDefault();
      keys[event.key]();
    }
  });

  tools.addEventListener('click', (event) => {
    const button = event.target.closest('button[data-zoom]');
    const actions = { in: () => zoom(ZOOM_STEP), out: () => zoom(1 / ZOOM_STEP), fit };
    actions[button?.dataset.zoom]?.();
  });

  window.addEventListener('beforeprint', fit);

  elements.forEach(prepare);
  svg.setAttribute('role', 'group');
  svg.setAttribute('aria-roledescription', 'diagram');
  tools.hidden = false;
  viewer.classList.add('is-interactive');
})();
