import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import { FallbackBanner } from "@/components/FallbackBanner";
import type { StackGap } from "@/types";

import { useGeneratePath } from "../api";
import { AddSkillPanel } from "./AddSkillPanel";
import { LearnForBanner } from "./LearnForBanner";
import { LearnOrder } from "./LearnOrder";
import { QuestHeader } from "./QuestHeader";
import { SkillTree } from "./SkillTree";

/** Gap for a stack goal: quest header, skill tree (add, remove, approve), learn order with start
 * here. The step cards live on the Path page, once the path is generated. */
export function StackGapView({
  gap,
  onRetry,
  retrying,
}: {
  gap: StackGap;
  onRetry: () => void;
  retrying: boolean;
}) {
  // Opened from Experience → "Learn a skill", the add panel starts open.
  const [adding, setAdding] = useState(!!gap.learnFor);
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
      {gap.learnFor && <LearnForBanner target={gap.learnFor} />}
      <QuestHeader gap={gap} generating={generate.isPending} onGenerate={onGenerate} />
      {gap.notice && (
        <FallbackBanner message={gap.notice.text} onRetry={onRetry} retrying={retrying} />
      )}
      <SkillTree
        tree={gap.tree}
        variant="stack"
        note={gap.lockNote}
        canAdd={gap.editable}
        addOpen={adding && gap.editable}
        onToggleAdd={() => setAdding((a) => !a)}
        addPanel={<AddSkillPanel addable={gap.addable} />}
        cards={gap.groups.flatMap((g) => g.cards)}
      />
      {gap.order && <LearnOrder order={gap.order} startHere={gap.startHere} />}
    </div>
  );
}
