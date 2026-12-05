import { Table, TableBody, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import type { UserSkill } from "@/types";

import { SkillRow } from "./SkillRow";

type SkillTableProps = { userId: string; skills: UserSkill[] };

export function SkillTable({ userId, skills }: SkillTableProps) {
  if (skills.length === 0) {
    return <p className="text-muted-foreground">No skills yet. Find your first one below.</p>;
  }
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Skill</TableHead>
          <TableHead>Level and experience</TableHead>
          <TableHead className="text-right">
            <span className="sr-only">Actions</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {skills.map((skill) => (
          <SkillRow key={skill.skillId} userId={userId} skill={skill} />
        ))}
      </TableBody>
    </Table>
  );
}
