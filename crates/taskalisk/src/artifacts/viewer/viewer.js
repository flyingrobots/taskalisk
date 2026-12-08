// The viewer of dag.html (flyingrobots/taskalisk#236). It draws the
// diagram the compiler wrote into the data block with Pele, then adds what
// Pele does not: a mark per state, links that open in a new tab, a
// viewBox controller for pan, zoom and fit, and a search that focuses the
// view on one issue's network (flyingrobots/taskalisk#237), and filters
// that light the frontier, the closed issues or the critical path
// (flyingrobots/taskalisk#238). It computes nothing about the plan: every
// state, link, group, edge and filtered set comes from the data block,
// and a network is walked over dag.json's edges, never read from the
// drawing. Text from the data, and the search text, is only
// ever set as text or as an attribute value, never parsed as markup, and
// nothing is written to the console.
(function () {
  "use strict";
  var SVG = "http://www.w3.org/2000/svg";
  var root = document.documentElement;
  var status = document.getElementById("status");
  var viewport = document.getElementById("viewport");
  var host = document.getElementById("diagram");

  function say(state, message) {
    root.setAttribute("data-viewer", state);
    status.textContent = message;
  }

  var data;
  try {
    data = JSON.parse(document.getElementById("dag-data").textContent);
  } catch (error) {
    say("error", "The page's data block could not be read.");
    return;
  }
  var nodes = data.nodes;
  if (nodes.length === 0) {
    say("empty", "This plan has no node to draw.");
    return;
  }
  var byKey = new Map();
  nodes.forEach(function (node) { byKey.set(node.key, node); });
  var keyOf = new Map();
  nodes.forEach(function (node) { keyOf.set(node.id, node.key); });
  var legend = new Map();
  data.legend.forEach(function (entry) { legend.set(entry.state, entry); });
  var titles = new Map();
  data.graph.nodes.forEach(function (node) {
    if (typeof node.title === "string") titles.set(node.id, node.title);
  });

  var svg = null;
  var natural = null;
  var view = null;
  // Each drawn node's group element, by issue reference.
  var elements = new Map();
  // Each drawn arrow's group element, with the issues it joins. Pele names
  // an arrow L_FROM_TO_N after the keys of its ends.
  var arrows = [];
  var ends = new Map();
  ["declared", "reduced", "completed"].forEach(function (kind) {
    (data.graph.edges[kind] || []).forEach(function (edge) {
      var from = keyOf.get(edge.from);
      var to = keyOf.get(edge.to);
      if (from && to) ends.set("L_" + from + "_" + to, edge);
    });
  });

  function apply() {
    svg.setAttribute("viewBox", [view.x, view.y, view.w, view.h].join(" "));
  }

  function aspect() {
    var box = viewport.getBoundingClientRect();
    return box.height > 0 ? box.width / box.height : 1;
  }

  // Fits a box (diagram units) into the viewport, with a margin.
  function show(box) {
    var a = aspect();
    var w = box.w * 1.04 + 16;
    var h = box.h * 1.04 + 16;
    if (w / h < a) w = h * a; else h = w / a;
    view = { x: box.x + box.w / 2 - w / 2, y: box.y + box.h / 2 - h / 2, w: w, h: h };
    apply();
  }

  function fit() {
    if (svg) show(natural);
  }

  // The diagram point under a client point.
  function point(clientX, clientY) {
    var matrix = svg.getScreenCTM();
    if (!matrix) return { x: view.x + view.w / 2, y: view.y + view.h / 2 };
    var p = svg.createSVGPoint();
    p.x = clientX;
    p.y = clientY;
    return p.matrixTransform(matrix.inverse());
  }

  function zoom(factor, centre) {
    if (!svg) return;
    var c = centre || { x: view.x + view.w / 2, y: view.y + view.h / 2 };
    var largest = Math.max(natural.w, natural.h) * 4;
    var w = Math.min(Math.max(view.w / factor, 40), largest);
    var scale = w / view.w;
    view = {
      x: c.x - (c.x - view.x) * scale,
      y: c.y - (c.y - view.y) * scale,
      w: w,
      h: view.h * scale,
    };
    apply();
  }

  function pan(dx, dy) {
    if (!svg) return;
    view.x += dx;
    view.y += dy;
    apply();
  }

  // Brings a node into view when it takes focus outside it.
  function reveal(group) {
    var matrix = group.transform.baseVal.consolidate();
    if (!matrix) return;
    var x = matrix.matrix.e;
    var y = matrix.matrix.f;
    var inside = x > view.x && x < view.x + view.w && y > view.y && y < view.y + view.h;
    if (!inside) {
      view.x = x - view.w / 2;
      view.y = y - view.h / 2;
      apply();
    }
  }

  function decorate(element) {
    svg = element;
    svg.removeAttribute("width");
    svg.removeAttribute("height");
    var box = svg.viewBox.baseVal;
    natural = { x: box.x, y: box.y, w: box.width, h: box.height };
    elements.clear();
    arrows = [];
    svg.querySelectorAll("g.pele-edge[data-id]").forEach(function (group) {
      var edge = ends.get(group.getAttribute("data-id").replace(/_[0-9]+$/, ""));
      if (edge) arrows.push({ group: group, from: edge.from, to: edge.to });
    });
    svg.querySelectorAll("g.pele-node[data-id]").forEach(function (group) {
      var node = byKey.get(group.getAttribute("data-id"));
      if (!node) return;
      elements.set(node.id, group);
      var entry = legend.get(node.state);
      var words = entry ? entry.words : node.state;
      var title = titles.get(node.id);
      var label = node.id + ", " + words + (title ? ": " + title : "");
      var link = group.querySelector("a");
      if (link) {
        if (node.url && link.getAttribute("href") === node.url) {
          link.setAttribute("target", "_blank");
          link.setAttribute("rel", "noopener");
          link.setAttribute("aria-label", label);
        } else {
          link.removeAttribute("href");
        }
      }
      var shape = group.querySelector("rect");
      if (entry && shape) {
        var mark = document.createElementNS(SVG, "text");
        mark.setAttribute("class", "viewer-mark");
        mark.setAttribute("aria-hidden", "true");
        mark.setAttribute("x", String(shape.x.baseVal.value + 5));
        mark.setAttribute("y", String(shape.y.baseVal.value + 15));
        mark.setAttribute("fill", entry.text);
        mark.textContent = entry.mark;
        (link || group).appendChild(mark);
      }
    });
    fit();
  }

  var mounted;
  try {
    mounted = pele.mount(host, data.diagram, {
      zoom: false,
      autoDirection: false,
      limit: Math.max(50000, data.diagram.length),
      maxEdges: Math.max(5000, data.graph.edges.reduced.length + data.graph.edges.completed.length),
      outputLimit: Math.max(4000000, 40000 * nodes.length),
      linkSchemes: ["https"],
      linkRel: "noopener",
      onRender: function () {
        var drawn = host.querySelector("svg");
        if (drawn) decorate(drawn);
      },
      onError: function () {},
    });
  } catch (error) {
    say("error", "Pele could not draw the diagram: " + String(error && error.message));
    return;
  }
  if (mounted.error) {
    say("error", "Pele could not draw the diagram: " + String(mounted.error.message || mounted.error));
    return;
  }
  if (!svg) {
    var drawn = host.querySelector("svg");
    if (drawn) decorate(drawn);
  }
  if (!svg) {
    say("error", "Pele drew no diagram.");
    return;
  }
  root.setAttribute("data-nodes", String(nodes.length));
  say("ok", nodes.length + (nodes.length === 1 ? " node" : " nodes") + " drawn.");
  // The status line now takes its place: fit the view to what is left.
  fit();

  document.getElementById("zoom-in").addEventListener("click", function () { zoom(1.25); });
  document.getElementById("zoom-out").addEventListener("click", function () { zoom(0.8); });
  document.getElementById("fit").addEventListener("click", fit);

  // Search (flyingrobots/taskalisk#237). Each node is found by its issue
  // reference, title, repository and milestone. Choosing one dims every
  // node outside its network, its ancestors and descendants over the
  // edges of dag.json, moves none, and frames the network around it.
  var input = document.getElementById("search");
  var list = document.getElementById("search-results");
  var told = document.getElementById("search-status");
  var records = new Map();
  data.graph.nodes.forEach(function (node) { records.set(node.id, node); });

  function milestoneOf(record) {
    var m = record && record.milestone;
    if (m && typeof m === "object") m = m.title;
    return typeof m === "string" ? m : "";
  }

  var index = nodes.map(function (node) {
    var record = records.get(node.id);
    var title = titles.get(node.id) || "";
    var hash = node.id.lastIndexOf("#");
    var repository = hash < 0 ? node.id : node.id.slice(0, hash);
    var milestone = milestoneOf(record);
    return {
      id: node.id,
      title: title,
      milestone: milestone,
      // One field to a line, so a search never spans two fields.
      text: [node.id, title, repository, milestone].join("\n").toLowerCase(),
    };
  });

  // The edges of dag.json, both ways; a completed prerequisite is an edge.
  var parents = new Map();
  var children = new Map();
  function link(edges) {
    (edges || []).forEach(function (edge) {
      if (!parents.has(edge.to)) parents.set(edge.to, new Set());
      if (!children.has(edge.from)) children.set(edge.from, new Set());
      parents.get(edge.to).add(edge.from);
      children.get(edge.from).add(edge.to);
    });
  }
  link(data.graph.edges.declared);
  link(data.graph.edges.reduced);
  link(data.graph.edges.completed);

  // Every node reached from `id` through `next`, without `id` itself.
  function reach(id, next) {
    var seen = new Set();
    var stack = [id];
    while (stack.length > 0) {
      var step = next.get(stack.pop());
      if (!step) continue;
      step.forEach(function (other) {
        if (other !== id && !seen.has(other)) {
          seen.add(other);
          stack.push(other);
        }
      });
    }
    return seen;
  }

  var matches = [];
  var active = -1;
  var chosen = null;

  function plural(n, one, many) {
    return n + " " + (n === 1 ? one : many);
  }

  // The box of a drawn node, in diagram units.
  function boxOf(group) {
    var matrix = group.transform.baseVal.consolidate();
    var shape = group.querySelector("rect");
    if (!matrix || !shape) return null;
    return {
      x: matrix.matrix.e + shape.x.baseVal.value,
      y: matrix.matrix.f + shape.y.baseVal.value,
      w: shape.width.baseVal.value,
      h: shape.height.baseVal.value,
      cx: matrix.matrix.e,
      cy: matrix.matrix.f,
    };
  }

  // Centres the view on the chosen node, wide and tall enough for its
  // whole network.
  function frame() {
    var centre = boxOf(elements.get(chosen.id));
    if (!centre) return;
    var across = 0;
    var down = 0;
    chosen.network.forEach(function (id) {
      var box = elements.has(id) ? boxOf(elements.get(id)) : null;
      if (!box) return;
      across = Math.max(across, Math.abs(box.x - centre.cx), Math.abs(box.x + box.w - centre.cx));
      down = Math.max(down, Math.abs(box.y - centre.cy), Math.abs(box.y + box.h - centre.cy));
    });
    show({ x: centre.cx - across, y: centre.cy - down, w: 2 * across, h: 2 * down });
  }

  // Filters (flyingrobots/taskalisk#238). Each set is read from dag.json:
  // its frontier, its nodes whose state is done, and its critical path.
  // All has no set: it keeps every node.
  var filters = [
    { id: "filter-all", words: "All", set: null },
    { id: "filter-frontier", words: "Open Frontier", set: new Set(data.graph.frontier || []) },
    {
      id: "filter-closed",
      words: "Closed Issues",
      set: new Set(data.graph.nodes.filter(function (node) { return node.state === "done"; })
        .map(function (node) { return node.id; })),
    },
    { id: "filter-critical", words: "Critical Path", set: new Set(data.graph.critical_path || []) },
  ];
  var filter = filters[0];

  // Whether a node is lit: inside the filter's set, and inside the chosen
  // network when there is one.
  function lit(id) {
    return (!filter.set || filter.set.has(id)) && (!chosen || chosen.network.has(id));
  }

  // Dims every node that is not lit, and every arrow with an end that is
  // not; moves nothing.
  function paint() {
    elements.forEach(function (group, id) {
      group.classList.toggle("viewer-dim", !lit(id));
      group.classList.toggle("viewer-chosen", chosen !== null && id === chosen.id);
    });
    arrows.forEach(function (arrow) {
      arrow.group.classList.toggle("viewer-dim", !(lit(arrow.from) && lit(arrow.to)));
    });
  }

  function lift() {
    if (!chosen) return;
    root.removeAttribute("data-focus");
    chosen = null;
    paint();
  }

  function choose(id) {
    lift();
    var before = reach(id, parents);
    var after = reach(id, children);
    var network = new Set([id]);
    before.forEach(function (other) { network.add(other); });
    after.forEach(function (other) { network.add(other); });
    var dimmed = 0;
    elements.forEach(function (group, other) {
      if (!network.has(other)) dimmed += 1;
    });
    chosen = { id: id, network: network };
    paint();
    root.setAttribute("data-focus", id);
    close();
    input.value = id;
    frame();
    told.textContent = "Showing " + id + " with " + plural(before.size, "prerequisite", "prerequisites") +
      " and " + plural(after.size, "dependent", "dependents") + "; " +
      plural(dimmed, "other issue", "other issues") + " dimmed.";
  }

  function close() {
    matches = [];
    active = -1;
    list.hidden = true;
    list.textContent = "";
    input.setAttribute("aria-expanded", "false");
    input.removeAttribute("aria-activedescendant");
  }

  function clear() {
    close();
    lift();
    input.value = "";
    told.textContent = "";
    fit();
  }

  function mark(next) {
    var options = list.children;
    if (active >= 0 && options[active]) options[active].setAttribute("aria-selected", "false");
    active = next;
    var option = options[active];
    option.setAttribute("aria-selected", "true");
    input.setAttribute("aria-activedescendant", option.id);
    if (option.scrollIntoView) option.scrollIntoView({ block: "nearest" });
  }

  function search() {
    var query = input.value.trim().toLowerCase();
    if (query === "") {
      clear();
      return;
    }
    lift();
    close();
    matches = index.filter(function (entry) { return entry.text.indexOf(query) >= 0; });
    var items = document.createDocumentFragment();
    matches.forEach(function (entry, i) {
      var option = document.createElement("li");
      option.id = "search-option-" + i;
      option.setAttribute("role", "option");
      option.setAttribute("aria-selected", "false");
      option.setAttribute("data-node", entry.id);
      option.textContent = entry.id + (entry.title ? ": " + entry.title : "") +
        (entry.milestone ? " (" + entry.milestone + ")" : "");
      items.appendChild(option);
    });
    list.appendChild(items);
    if (matches.length > 0) {
      list.hidden = false;
      input.setAttribute("aria-expanded", "true");
    }
    told.textContent = matches.length === 0 ? "No issue matches." :
      plural(matches.length, "issue matches.", "issues match.");
  }

  input.addEventListener("input", search);
  input.addEventListener("keydown", function (event) {
    switch (event.key) {
      case "ArrowDown":
        if (matches.length > 0) mark(active < 0 ? 0 : (active + 1) % matches.length);
        break;
      case "ArrowUp":
        if (matches.length > 0) mark(active <= 0 ? matches.length - 1 : active - 1);
        break;
      case "Enter":
        if (matches.length > 0) choose(matches[Math.max(active, 0)].id);
        break;
      case "Escape":
        clear();
        break;
      default:
        return;
    }
    event.preventDefault();
  });
  // A click on a result chooses it, and the search box keeps the focus.
  list.addEventListener("mousedown", function (event) { event.preventDefault(); });
  list.addEventListener("click", function (event) {
    var option = event.target.closest && event.target.closest("[role=option]");
    if (option) choose(option.getAttribute("data-node"));
  });
  document.getElementById("search-form").addEventListener("submit", function (event) {
    event.preventDefault();
  });
  // "/" moves to the search box from anywhere but a text field.
  document.addEventListener("keydown", function (event) {
    if (event.key !== "/" || event.target === input) return;
    event.preventDefault();
    input.focus();
  });
  // A filter button is a toggle: pressing the pressed filter returns to
  // All. Exactly one button is pressed at a time.
  var said = document.getElementById("filter-status");
  function pick(next) {
    filter = next === filter ? filters[0] : next;
    filters.forEach(function (entry) {
      document.getElementById(entry.id).setAttribute("aria-pressed", String(entry === filter));
    });
    paint();
    var shown = 0;
    elements.forEach(function (group, id) {
      if (!filter.set || filter.set.has(id)) shown += 1;
    });
    var dimmed = elements.size - shown;
    if (!filter.set) said.textContent = filter.words + ": " + shown + " shown.";
    else if (shown === 0) said.textContent = filter.words + ": no issue in this plan; " + dimmed + " dimmed.";
    else said.textContent = filter.words + ": " + shown + " shown, " + dimmed + " dimmed.";
  }
  filters.forEach(function (entry) {
    document.getElementById(entry.id).addEventListener("click", function () { pick(entry); });
  });

  window.addEventListener("resize", function () {
    if (chosen) frame(); else fit();
  });

  viewport.addEventListener("wheel", function (event) {
    event.preventDefault();
    zoom(event.deltaY < 0 ? 1.15 : 1 / 1.15, point(event.clientX, event.clientY));
  }, { passive: false });

  viewport.addEventListener("keydown", function (event) {
    var step = 0.1;
    switch (event.key) {
      case "ArrowLeft": pan(-view.w * step, 0); break;
      case "ArrowRight": pan(view.w * step, 0); break;
      case "ArrowUp": pan(0, -view.h * step); break;
      case "ArrowDown": pan(0, view.h * step); break;
      case "+": case "=": zoom(1.25); break;
      case "-": case "_": zoom(0.8); break;
      case "0": fit(); break;
      default: return;
    }
    event.preventDefault();
  });

  viewport.addEventListener("focusin", function (event) {
    var group = event.target.closest && event.target.closest("g.pele-node");
    if (group) reveal(group);
  });

  var drag = null;
  var suppress = false;
  // A drag is not a click on the node it ended over.
  viewport.addEventListener("click", function (event) {
    if (!suppress) return;
    suppress = false;
    event.preventDefault();
    event.stopPropagation();
  }, true);
  viewport.addEventListener("pointerdown", function (event) {
    suppress = false;
    if (event.button !== 0) return;
    drag = { x: event.clientX, y: event.clientY, moved: false, id: event.pointerId };
  });
  viewport.addEventListener("pointermove", function (event) {
    if (!drag || drag.id !== event.pointerId) return;
    var dx = event.clientX - drag.x;
    var dy = event.clientY - drag.y;
    if (!drag.moved && Math.abs(dx) + Math.abs(dy) < 4) return;
    if (!drag.moved) {
      drag.moved = true;
      viewport.setPointerCapture(event.pointerId);
      viewport.classList.add("dragging");
    }
    var rect = viewport.getBoundingClientRect();
    var scale = Math.max(view.w / rect.width, view.h / rect.height);
    pan(-dx * scale, -dy * scale);
    drag.x = event.clientX;
    drag.y = event.clientY;
  });
  function release(event) {
    if (!drag || drag.id !== event.pointerId) return;
    if (drag.moved) {
      viewport.classList.remove("dragging");
      suppress = true;
    }
    drag = null;
  }
  viewport.addEventListener("pointerup", release);
  viewport.addEventListener("pointercancel", release);
})();
