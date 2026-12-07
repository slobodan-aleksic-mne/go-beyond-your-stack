// Mock only, deleted with mock-api/. The roles a goal can aim for (GET /api/v1/goal-roles): general
// titles only ("Backend Engineer"), the same names as job titles. The user picks the stack to do
// the role in, so "Backend Engineer" + Django is a role goal on the Python / Django graph.
import raw from "./roles.json";

export const GOAL_ROLES: string[] = raw.jobTitles;

/** The role as listed, or undefined when it is not in the list. */
export const goalRoleOf = (title: string) => GOAL_ROLES.find((r) => r === title.trim());
