// The viewer of dag.html (flyingrobots/taskalisk#236). It draws the
// diagram the compiler wrote into the data block with Pele, then adds what
// Pele does not: a mark per state, links that open in a new tab, and a
// viewBox controller for pan, zoom and fit. It computes nothing about the
// plan: every state, link and group comes from the data block. Text from
// the data is only ever set as text or as an attribute value, never parsed
// as markup, and nothing is written to the console.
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
  var legend = new Map();
  data.legend.forEach(function (entry) { legend.set(entry.state, entry); });
  var titles = new Map();
  data.graph.nodes.forEach(function (node) {
    if (typeof node.title === "string") titles.set(node.id, node.title);
  });

  var svg = null;
  var natural = null;
  var view = null;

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
    svg.querySelectorAll("g.pele-node[data-id]").forEach(function (group) {
      var node = byKey.get(group.getAttribute("data-id"));
      if (!node) return;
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

  document.getElementById("zoom-in").addEventListener("click", function () { zoom(1.25); });
  document.getElementById("zoom-out").addEventListener("click", function () { zoom(0.8); });
  document.getElementById("fit").addEventListener("click", fit);
  window.addEventListener("resize", fit);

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
