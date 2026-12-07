import { useNavigate } from "react-router";

import { Wizard } from "@/features/onboarding/components/Wizard";

/** First run: the onboarding wizard; 'Analyze my gap' opens the Gap page. */
export function OnboardingPage() {
  const navigate = useNavigate();
  return <Wizard onCreated={() => void navigate("/gap")} />;
}
