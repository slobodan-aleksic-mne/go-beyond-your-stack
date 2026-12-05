import { PageHeader } from "@/components/PageHeader";
import { ProfilePanel } from "@/features/profile/components/ProfilePanel";
import { SkillsPanel } from "@/features/skills/components/SkillsPanel";
import { useCurrentUser } from "@/hooks/useCurrentUser";

export function ProfilePage() {
  const userId = useCurrentUser();
  return (
    <>
      <PageHeader
        title="Profile"
        description="What you know today and where you want to go. Your gap and path start here."
      />
      <div className="grid grid-cols-[minmax(0,1fr)] items-start gap-8 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
        <ProfilePanel userId={userId} />
        <SkillsPanel userId={userId} />
      </div>
    </>
  );
}
