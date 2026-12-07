import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import type { StackGap } from "@/types";

import { useGeneratePath } from "../api";
import { AddSkillPanel } from "./AddSkillPanel";
import { LearnOrder } from "./LearnOrder";
import { MissingSkills } from "./MissingSkills";
import { ProjectSuggestions } from "./ProjectSuggestions";
import { QuestHeader } from "./QuestHeader";
import { SkillTree } from "./SkillTree";

/** The gap of any goal: quest header, the list of missing skills (add, remove), a project's
 * suggestions, the same skills as a tree, and the learning order. */
export function StackGapView({ gap }: { gap: StackGap }) {
  const [adding, setAdding] = useState(false);
  const generate = useGeneratePath();
  const navigate = useNavigate();
  const onGenerate = () =>
    generate.mutate(undefined, {
      onSuccess: () => {
        toast.success("Learning path generated");
        void navigate("/path");
      },
      onError: (e) => toast.error(e.message),
    });
  return (
    <div className="space-y-5">
      <QuestHeader gap={gap} generating={generate.isPending} onGenerate={onGenerate} />
      <MissingSkills
        missing={gap.missing}
        editable={gap.editable}
        addOpen={adding && gap.editable}
        onToggleAdd={() => setAdding((a) => !a)}
        addPanel={<AddSkillPanel addable={gap.addable} />}
      />
      {gap.review && <ProjectSuggestions review={gap.review} editable={gap.editable} />}
      <SkillTree tree={gap.tree} note={gap.lockNote} cards={gap.groups.flatMap((g) => g.cards)} />
      {gap.order && <LearnOrder order={gap.order} startHere={gap.startHere} />}
    </div>
  );
}
