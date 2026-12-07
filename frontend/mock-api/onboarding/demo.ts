import { mockWrite } from "../core/mode";
import { emptyScenario, replaceScenario, switchUser } from "../core/scenario";

import experience from "./mocks/demo-experience.json";
import options from "./mocks/options.json";

/** Mock only: "Skip to demo profile" loads Ana's canonical state (path version 2, Ecto in progress, two roles and one project). */
export function loadDemo(): Promise<void> {
  return mockWrite(() => {
    switchUser("ana");
    replaceScenario({
      ...emptyScenario,
      user: { name: "Ana", homeStack: options.demo.homeStack },
      exunit: "approved",
      pathGenerated: true,
      skills: options.demo.skills.map((s) => ({ ...s, source: "profile" as const })),
      experience,
    });
  });
}
