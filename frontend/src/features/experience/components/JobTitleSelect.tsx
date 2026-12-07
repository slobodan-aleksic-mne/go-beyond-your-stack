import { API } from "@/api/client";
import { SearchSelect } from "@/components/SearchSelect";
import { Label } from "@/components/ui/label";

type JobTitleSelectProps = { value: string; error?: string; onChange: (title: string) => void };

/** The job title, picked from the API's paged list (GET /api/v1/job-titles); the API rejects others. */
export function JobTitleSelect({ value, error, onChange }: JobTitleSelectProps) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor="role-title">Job title</Label>
      <SearchSelect
        id="role-title"
        url={`${API}/job-titles`}
        value={value}
        selectedLabel={value || undefined}
        placeholder="Pick a job title"
        invalid={!!error}
        onChange={onChange}
      />
      {error && <p className="text-xs text-danger">{error}</p>}
    </div>
  );
}
