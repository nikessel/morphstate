```mermaid
stateDiagram-v2
    %% morphstate Order S
    state "Cart" as s_Cart
    state "Placed" as s_Placed
    s_Cart --> s_Placed: place
    state "Shipped" as s_Shipped
    s_Placed --> s_Shipped: ship
```

<script>
(function () {
  "use strict";
  if (window.morphstateDiagrams) { return; }
  window.morphstateDiagrams = true;
  var LT = String.fromCharCode(60);
  var escapeLabels = function (text) {
    return text.replace(/^(\s*state ")([^"]*)(")/gm, function (_, open, name, close) {
      return open + name.split(LT).join("#60;").split(">").join("#62;") + close;
    });
  };
  var collect = function () {
    var found = [];
    document.querySelectorAll("pre").forEach(function (pre) {
      var text = pre.textContent;
      var mark = /%% morphstate (\S+) (\S+)/.exec(text);
      if (mark && text.indexOf("stateDiagram-v2") !== -1) {
        found.push({ pre: pre, type: mark[1], param: mark[2], text: text });
      }
    });
    return found;
  };
  var join = function (blocks) {
    var joined = {};
    var order = [];
    blocks.forEach(function (block) {
      var key = block.type + " " + block.param;
      if (!joined[key]) {
        joined[key] = { type: block.type, param: block.param, lines: [] };
        order.push(key);
      }
      block.text.split("\n").forEach(function (line) {
        var l = line.trim();
        if (l === "" || l === "stateDiagram-v2" || l.indexOf("%%") === 0) { return; }
        if (joined[key].lines.indexOf(l) === -1) { joined[key].lines.push(l); }
      });
    });
    return order.map(function (key) { return joined[key]; });
  };
  var isDark = function () {
    var rgb = (getComputedStyle(document.body).backgroundColor.match(/[\d.]+/g) || ["255", "255", "255"]).map(Number);
    return 128 > 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
  };
  var draw = function (blocks, diagrams) {
    var mermaid = window.mermaid;
    mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: isDark() ? "dark" : "default" });
    var count = 0;
    var render = function (source, figure, done) {
      count += 1;
      mermaid.render("morphstate-diagram-" + count, escapeLabels(source)).then(function (out) {
        figure.innerHTML = out.svg;
        if (done) { done(); }
      }).catch(function () { figure.remove(); });
    };
    diagrams.forEach(function (diagram) {
      document.querySelectorAll("div.morphstate-diagrams").forEach(function (place) {
        if (place.getAttribute("data-type") !== diagram.type) { return; }
        var title = document.createElement("p");
        title.textContent = "States of " + diagram.param + ":";
        var figure = document.createElement("div");
        figure.className = "morphstate-diagram";
        place.appendChild(title);
        place.appendChild(figure);
        render("stateDiagram-v2\n" + diagram.lines.join("\n"), figure);
      });
    });
    blocks.forEach(function (block) {
      var wrap = block.pre.parentNode.classList.contains("example-wrap") ? block.pre.parentNode : block.pre;
      var figure = document.createElement("div");
      figure.className = "morphstate-diagram";
      wrap.parentNode.insertBefore(figure, wrap);
      render(block.text, figure, function () { wrap.style.display = "none"; });
    });
  };
  var start = function () {
    var blocks = collect();
    if (blocks.length === 0) { return; }
    var diagrams = join(blocks);
    if (window.mermaid) { draw(blocks, diagrams); return; }
    var script = document.createElement("script");
    script.src = "https://cdn.jsdelivr.net/npm/mermaid@11.17.2/dist/mermaid.min.js";
    script.integrity = "sha384-EOXBFmc3gx5mb+vn0vPvvGqACToJD24hhacX5Yx+8NUUQrHIle/Qi5Bg9o3zKwW2";
    script.crossOrigin = "anonymous";
    script.onload = function () { draw(blocks, diagrams); };
    document.head.appendChild(script);
  };
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();
</script>
