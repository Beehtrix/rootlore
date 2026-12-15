import { h } from "preact";
import { render } from "preact-render-to-string";
import { expect, test } from "vitest";
import { Choices, SettingsSection, Switch } from "./vault_web_settings_ui.tsx";

test("設定の見出しは、アイコンと名前を1つの組にして出す", () => {
  const html = render(
    h(SettingsSection, {
      icon: h("svg", { "data-icon": "globe" }),
      title: "Language",
      children: "body",
    }),
  );
  expect(html).toContain('class="vw-settings-title"');
  expect(html).toContain('class="vw-settings-icon" aria-hidden="true"');
  expect(html).toContain("Language");
  expect(html).toContain("body");
});

test("選択肢は選択状態を持ち、選んでいるものだけチェックを付ける", () => {
  const options: [string, string, unknown][] = [
    ["auto", "System", h("span", { "data-icon": "monitor" })],
    ["light", "Light", h("span", { "data-icon": "sun" })],
  ];
  const html = render(
    h(Choices, {
      label: "Theme",
      options: options as any,
      value: "light",
      onChange: () => {},
    }),
  );
  expect(html).toContain('role="radiogroup"');
  expect(html).toContain('aria-label="Theme"');
  expect(html.match(/role="radio"/g)).toHaveLength(2);
  expect(html.match(/aria-checked="true"/g)).toHaveLength(1);
  // アイコンとチェックは読み上げの名前から外す
  expect(html).toContain('data-icon="sun"');
  expect(
    html.match(/class="vw-choice-check" aria-hidden="true"/g),
  ).toHaveLength(1);
});

test("スイッチは入り切りを role=switch と aria-checked で伝え、状態の言葉を出す", () => {
  const on = render(
    h(Switch, {
      label: "Error reports",
      checked: true,
      onLabel: "Send",
      offLabel: "Don't send",
      onChange: () => {},
    }),
  );
  expect(on).toContain('role="switch"');
  expect(on).toContain('aria-checked="true"');
  expect(on).toContain('aria-label="Error reports"');
  expect(on).toContain("Send");
  expect(on).not.toContain("disabled");

  const off = render(
    h(Switch, {
      label: "Error reports",
      checked: false,
      onLabel: "Send",
      offLabel: "Skip",
      disabled: true,
      onChange: () => {},
    }),
  );
  expect(off).toContain('aria-checked="false"');
  expect(off).toContain("Skip");
  expect(off).toContain("disabled");
});
