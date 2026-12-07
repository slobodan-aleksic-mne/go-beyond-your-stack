import { ArrowRight } from "lucide-react";
import { useState, type ReactNode } from "react";
import { toast } from "sonner";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { ProgressBar } from "@/components/ProgressBar";
import { Accordion } from "@/components/ui/accordion";
import { Button } from "@/components/ui/button";
import type { GoalType, OnboardingDraft, WizardStepId } from "@/types";

import { useCheckNow, useCreateUser, useOnboardingCheck, useOnboardingOptions } from "../api";
import { StepGoal } from "./StepGoal";
import { StepHomeStack } from "./StepHomeStack";
import { StepName } from "./StepName";
import { StepSkills } from "./StepSkills";
import { WizardStep } from "./WizardStep";
import { empty, ORDER, TITLES } from "./wizardSteps";

/** The vertical onboarding wizard: one step open, finished steps collapse, later steps stay locked. */
export function Wizard({ onCreated }: { onCreated: () => void }) {
  const options = useOnboardingOptions();
  const [draft, setDraft] = useState(empty);
  const [open, setOpen] = useState<string>("name");
  const [goalType, setGoalType] = useState<GoalType>("stack");
  const check = useOnboardingCheck(draft);
  const checkNow = useCheckNow();
  const create = useCreateUser();

  if (options.error) return <ErrorState error={options.error} onRetry={() => options.refetch()} />;
  // The draft stays in state, so Retry brings the wizard back as it was.
  if (check.error) return <ErrorState error={check.error} onRetry={() => check.refetch()} />;
  if (options.isPending || !check.data) return <LoadingState label="Loading the setup" />;
  const c = check.data;
  const done = (id: WizardStepId) => c.steps.find((s) => s.id === id)?.done ?? false;
  const attempted = (id: WizardStepId) => draft.confirmed.includes(id);
  const edit = (change: Partial<OnboardingDraft>) => setDraft((d) => ({ ...d, ...change }));

  async function confirm(id: WizardStepId) {
    const next = { ...draft, confirmed: [...new Set([...draft.confirmed, id])] };
    setDraft(next);
    const result = await checkNow(next).catch(() => null);
    if (!result) return; // The check's own error is on screen.
    const nextOpen = ORDER.find((s) => !result.steps.find((x) => x.id === s)?.done);
    if (!result.steps.find((s) => s.id === id)?.done) return;
    setOpen(nextOpen ?? "");
    // The step just closed held the keyboard focus: move it on, once the next one is unlocked.
    const target = nextOpen ? `wizard-step-${nextOpen}` : "wizard-analyze";
    setTimeout(() => document.getElementById(target)?.focus(), 50);
  }

  function analyze() {
    create.mutate(draft, {
      onSuccess: onCreated,
      onError: (e) => toast.error(e.message),
    });
  }

  const bodies: Record<WizardStepId, ReactNode> = {
    name: (
      <StepName
        value={draft.name}
        error={attempted("name") ? c.errors.name : undefined}
        onChange={(name) => edit({ name })}
        onContinue={() => confirm("name")}
      />
    ),
    home: (
      <StepHomeStack
        value={draft.homeStack}
        skills={draft.skills}
        skillErrors={attempted("home") ? c.errors : {}}
        onSkills={(skills) => edit({ skills })}
        error={attempted("home") ? c.errors.homeStack : undefined}
        onChange={(homeStack) => edit({ homeStack })}
        onContinue={() => confirm("home")}
      />
    ),
    skills: (
      <StepSkills
        skills={draft.skills}
        quickAdd={c.quickAdd}
        addedText={c.addedText}
        errors={c.errors}
        showErrors={attempted("skills")}
        onChange={(skills) => edit({ skills })}
        onContinue={() => confirm("skills")}
      />
    ),
    goal: (
      <StepGoal
        options={options.data}
        stacks={c.goalStacks}
        homeStack={draft.homeStack}
        goal={draft.goal}
        type={goalType}
        error={attempted("goal") ? c.errors.goal : undefined}
        onType={setGoalType}
        onChange={(goal) => edit({ goal })}
        onDone={() => confirm("goal")}
      />
    ),
  };

  return (
    <div className="space-y-5">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">Set up your profile</h1>
        <p className="text-sm text-muted-foreground">
          Four short steps. We map your next stack onto what you already know.
        </p>
      </div>
      <div className="flex items-center gap-3">
        <ProgressBar percent={c.percent} label="Setup progress" />
        <span className="shrink-0 font-mono text-xs text-muted-foreground">
          {c.doneCount} of 4 done
        </span>
      </div>
      <Accordion
        type="single"
        collapsible
        value={open}
        onValueChange={setOpen}
        className="space-y-3"
      >
        {ORDER.map((id, i) => (
          <WizardStep
            key={id}
            value={id}
            number={i + 1}
            title={TITLES[id]}
            summary={c.steps.find((s) => s.id === id)?.summary ?? ""}
            done={done(id)}
            open={open === id}
            locked={ORDER.slice(0, i).some((p) => !done(p))}
          >
            {bodies[id]}
          </WizardStep>
        ))}
      </Accordion>
      <div className="flex flex-wrap items-center justify-between gap-3 pt-2">
        <p className="text-xs text-muted-foreground">{c.readyText}</p>
        <Button id="wizard-analyze" disabled={!c.canAnalyze || create.isPending} onClick={analyze}>
          {create.isPending ? "Analyzing…" : "Analyze my gap"} <ArrowRight aria-hidden />
        </Button>
      </div>
    </div>
  );
}
