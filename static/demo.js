// Runs one of the Rust engines in demo.wasm on what the visitor enters.
for (const demo of document.querySelectorAll("[data-demo]")) start(demo);

async function start(demo) {
  const note = demo.querySelector("[data-note]");
  const output = demo.querySelector("[data-output]");
  const inputs = [...demo.querySelectorAll("[data-input]")];
  let ask;
  try {
    note.textContent = "Loading the engine…";
    const file = await fetch("demo.wasm");
    if (!file.ok) throw new Error(file.status);
    ask = engine((await WebAssembly.instantiate(await file.arrayBuffer(), {})).instance.exports);
  } catch {
    note.textContent = "The demo could not start in this browser.";
    return;
  }

  function update() {
    const request = { demo: demo.dataset.demo };
    // No more tasks can pass or break than there are. A lower `max` also lowers the value.
    const [tasks, passed, broken, repaired] = ["tasks", "passed", "broken", "repaired"].map((name) => demo.querySelector(`#${name}`));
    if (tasks) {
      passed.max = tasks.value;
      broken.max = Math.min(60, passed.value);
      repaired.max = Math.min(60, tasks.value - passed.value);
    }
    for (const input of inputs) {
      request[input.dataset.input] = input.type === "range" ? input.valueAsNumber : input.value;
      const value = demo.querySelector(`[data-value=${input.id}]`);
      if (value) value.textContent = input.value;
    }
    output.replaceChildren(...views[request.demo](ask(request), request));
  }
  demo.addEventListener("input", update);
  note.hidden = true;
  demo.querySelector("[data-form]").hidden = false;
  update();
}

function engine({ memory, allocate, run, release }) {
  return (request) => {
    const bytes = new TextEncoder().encode(JSON.stringify(request));
    const address = allocate(bytes.length);
    new Uint8Array(memory.buffer, address, bytes.length).set(bytes);
    const result = BigInt.asUintN(64, run(address, bytes.length));
    const [start, length] = [Number(result & 0xffffffffn), Number(result >> 32n)];
    const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, start, length)));
    release(start, length);
    return answer;
  };
}

function element(name, text, className = "") {
  return Object.assign(document.createElement(name), { textContent: text, className });
}

const views = {
  guardrails: ({ hidden }) =>
    hidden.split(/(\[[A-Z_]+_\d+\])/).map((part, i) => (i % 2 ? element("mark", part) : part)),
  cache: ({ difference }) => difference
    ? [element("strong", "Kept apart", "good"), `They differ in ${difference}. The model gets asked again.`]
    : [element("strong", "No difference found", "unsure"), "If the similarity is high enough too, the saved answer is reused."],
  gate({ verdict, change, low, high }, { tasks, passed }) {
    const points = (value) => `${value > 0 ? "+" : ""}${(100 * value).toFixed(1).replace("-", "−")}`;
    const [text, tone] = {
      pass: ["Pass", "good"],
      regressed: ["Worse: blocked", "bad"],
      unclear: ["Can't tell: blocked", "unsure"],
    }[verdict];
    const share = Math.round((100 * passed) / tasks);
    return [
      element("strong", text, tone),
      `From ${share}% to ${Math.round(share + 100 * change)}%: ${points(change)} points.\nLikely between ${points(low)} and ${points(high)}.`,
    ];
  },
};
