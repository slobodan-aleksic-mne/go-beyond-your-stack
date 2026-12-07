import { BookOpen } from "lucide-react";

import { SourceBadge } from "@/components/SourceBadge";
import type { LessonSection } from "@/types";

/** The AI's longer lesson for the current step, section by section (plain text, as written). */
export function StepLesson({ lesson }: { lesson: LessonSection[] }) {
  return (
    <section aria-labelledby="lesson-title" className="space-y-2">
      <h3 id="lesson-title" className="flex flex-wrap items-center gap-2 text-sm font-medium">
        <BookOpen aria-hidden className="size-4 text-brand" />
        The lesson
        <SourceBadge source="ai" />
      </h3>
      <div className="grid gap-2 sm:grid-cols-2">
        {lesson.map((s) => (
          <div key={s.title} className="space-y-1 rounded-lg border p-3">
            <p className="text-xs font-semibold">{s.title}</p>
            <p className="text-xs leading-relaxed text-muted-foreground">{s.text}</p>
          </div>
        ))}
      </div>
    </section>
  );
}
