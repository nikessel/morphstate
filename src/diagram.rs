//! State diagrams in the documentation: a Mermaid block of its transitions on each impl, and a
//! script on the struct that joins the blocks of each state parameter into one diagram.
//!
//! Each impl's macro sees only that impl, so the whole machine can only be drawn on the page of
//! the struct, where all its impls are listed. Without the script, the blocks show as text, and
//! the text still lists every edge.

/// Where an edge starts.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Start {
    /// From one state, as spelled.
    State(String),
    /// From any state of a state parameter without a list.
    Any,
}

/// An edge of a diagram.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Edge {
    /// Where it starts.
    pub(crate) from: Start,
    /// The state it ends in, as spelled.
    pub(crate) to: String,
    /// The name of its transition, with " fails" for an edge to an error state.
    pub(crate) label: String,
}

/// The node id of the node for any state; no state's id can be this, since every state's id
/// starts with `s_`.
const ANY_ID: &str = "any";

/// A node id for a state, made from its spelling so that the same state has the same id in
/// every block and two states never share one: each character that is not an ASCII letter or
/// digit is written as `_`, its code point in hex, and `_`.
pub(crate) fn node_id(spelling: &str) -> String {
    let mut id = String::from("s_");
    for c in spelling.chars() {
        if c.is_ascii_alphanumeric() {
            id.push(c);
        } else {
            id.push_str(&format!("_{:x}_", u32::from(c)));
        }
    }
    id
}

/// The Mermaid block for the edges of one state parameter in one impl, as markdown.
pub(crate) fn impl_block(type_name: &str, param: &str, edges: &[Edge]) -> String {
    let mut states: Vec<String> = Vec::new();
    let mut any = false;
    for edge in edges {
        match &edge.from {
            Start::State(s) if !states.contains(s) => states.push(s.clone()),
            Start::Any => any = true,
            Start::State(_) => {}
        }
        if !states.contains(&edge.to) {
            states.push(edge.to.clone());
        }
    }
    let mut out = String::from("\n\n```mermaid\nstateDiagram-v2\n");
    out.push_str(&format!("    %% morphstate {type_name} {param}\n"));
    if any {
        out.push_str(&format!("    state \"any state\" as {ANY_ID}\n"));
    }
    for state in &states {
        // A quote would end the label; Mermaid reads `#quot;` as one.
        let label = state.replace('"', "#quot;");
        out.push_str(&format!("    state \"{label}\" as {}\n", node_id(state)));
    }
    let mut written: Vec<String> = Vec::new();
    for edge in edges {
        let from = match &edge.from {
            Start::State(s) => node_id(s),
            Start::Any => ANY_ID.to_owned(),
        };
        let line = format!("    {from} --> {}: {}\n", node_id(&edge.to), edge.label);
        if !written.contains(&line) {
            out.push_str(&line);
            written.push(line);
        }
    }
    out.push_str("```\n");
    out
}

/// The pinned Mermaid release the script loads, and its subresource integrity hash.
const MERMAID_URL: &str = "https://cdn.jsdelivr.net/npm/mermaid@11.17.2/dist/mermaid.min.js";
const MERMAID_SRI: &str = "sha384-EOXBFmc3gx5mb+vn0vPvvGqACToJD24hhacX5Yx+8NUUQrHIle/Qi5Bg9o3zKwW2";

/// The script that joins and draws the diagrams. It holds no `<`, which rustdoc would read as
/// the start of an HTML tag, and no blank line.
const SCRIPT: &str = r##"(function () {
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
    script.src = "MERMAID_URL";
    script.integrity = "MERMAID_SRI";
    script.crossOrigin = "anonymous";
    script.onload = function () { draw(blocks, diagrams); };
    document.head.appendChild(script);
  };
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();"##;

/// The documentation the struct gets: a place for the joined diagrams, and the script.
pub(crate) fn struct_doc(type_name: &str) -> String {
    format!(
        "\n\n<div class=\"morphstate-diagrams\" data-type=\"{type_name}\"></div>{}",
        script_doc()
    )
}

/// The script, as documentation.
pub(crate) fn script_doc() -> String {
    let script = SCRIPT
        .replace("MERMAID_URL", MERMAID_URL)
        .replace("MERMAID_SRI", MERMAID_SRI);
    format!("\n\n<script>\n{script}\n</script>\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_ids_are_letters_digits_and_escapes() {
        assert_eq!(node_id("Cart"), "s_Cart");
        assert_eq!(node_id("Tagged<u8>"), "s_Tagged_3c_u8_3e_");
        assert_eq!(node_id("a_b"), "s_a_5f_b");
        assert_eq!(node_id("crate::Cart"), "s_crate_3a__3a_Cart");
    }

    #[test]
    fn different_spellings_never_share_a_node_id() {
        let spellings = [
            "a_b",
            "a<b",
            "a>b",
            "a b",
            "a_3c_b",
            "a::b",
            "a:b",
            "(a, b)",
            "(a,b)",
            "a",
            "A",
            "Tagged<u8>",
            "Tagged_u8",
            "any",
            "s_any",
            "&'a str",
            "[u8; 4]",
            "é",
        ];
        let ids: Vec<String> = spellings.iter().map(|s| node_id(s)).collect();
        for (i, id) in ids.iter().enumerate() {
            assert!(id.starts_with("s_"), "{id}");
            assert!(
                id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "{id}"
            );
            assert_eq!(
                ids.iter().filter(|other| *other == id).count(),
                1,
                "{}",
                spellings[i]
            );
        }
        assert!(!ids.contains(&ANY_ID.to_owned()));
    }

    #[test]
    fn a_quote_in_a_state_stays_inside_its_label() {
        let edges = [Edge {
            from: Start::State("Tagged<'\"'>".to_owned()),
            to: "Done".to_owned(),
            label: "finish".to_owned(),
        }];
        let block = impl_block("Holder", "S", &edges);
        let line = block
            .lines()
            .find(|line| line.contains("Tagged"))
            .unwrap_or_default();
        assert_eq!(
            line,
            "    state \"Tagged<'#quot;'>\" as s_Tagged_3c__27__22__27__3e_"
        );
        assert_eq!(line.matches('"').count(), 2);
    }

    #[test]
    fn the_script_holds_no_tag_opener_and_no_blank_line() {
        let doc = struct_doc("Order");
        let script = doc.split("<script>").nth(1).unwrap_or_default();
        let script = script.split("</script>").next().unwrap_or_default();
        assert!(!script.contains('<'));
        assert!(!script.contains("\n\n"));
        assert!(script.contains(MERMAID_SRI));
        assert!(!script.contains("MERMAID_URL"));
    }
}
