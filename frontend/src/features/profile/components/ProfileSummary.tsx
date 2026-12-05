import { Badge } from "@/components/ui/badge";
import type { Profile, StackTier } from "@/types";

const tierLabel: Record<StackTier, string> = {
  close: "Close to your stack",
  medium: "Medium distance",
  far: "Far from your stack",
};

export function ProfileSummary({ profile }: { profile: Profile }) {
  const { goal } = profile;
  return (
    <section aria-labelledby="profile-name" className="space-y-5">
      <div>
        <h2 id="profile-name" className="text-2xl font-semibold">
          {profile.displayName}
        </h2>
        <p className="text-muted-foreground">
          {profile.headline}. Home stack: {profile.homeStack}.
        </p>
      </div>
      {goal ? (
        <div className="rounded-lg border-l-4 border-primary bg-card p-4">
          <p className="text-sm text-muted-foreground">Current goal</p>
          <p className="mt-1 text-lg font-medium">{goal.title}</p>
          {goal.description && <p className="mt-1 text-sm">{goal.description}</p>}
          {goal.tier && (
            <Badge variant="secondary" className="mt-3">
              {tierLabel[goal.tier]}
            </Badge>
          )}
        </div>
      ) : (
        <p className="text-muted-foreground">No goal yet. Set one below to get a learning path.</p>
      )}
    </section>
  );
}
