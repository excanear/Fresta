import { expect, it } from "vitest";
import { parseInline, parseMarkdown } from "./markdown";

it("reads headings, lists, code and paragraphs", () => {
  expect(parseMarkdown("# Um\ntexto\nsegue\n\n1. a\n2. b\n- c\n```py\n# não é título\n```\nfim").map((block) => block.kind)).toEqual(["heading", "text", "list", "list", "code", "text"]);
});

it("keeps everything when a code block never ends", () => {
  expect(parseMarkdown("```\n<script>x</script>")).toEqual([{ kind: "code", text: "<script>x</script>" }]);
});

it("leaves links and HTML as plain text", () => {
  expect(parseInline("[a](http://x) <b>`c`** **d**")).toEqual([
    { kind: "text", text: "[a](http://x) <b>" },
    { kind: "code", text: "c" },
    { kind: "text", text: "** " },
    { kind: "bold", text: "d" },
  ]);
});
