import { createBrowserRouter } from "react-router";

import { AppLayout } from "@/layouts/AppLayout";
import { OnboardingLayout } from "@/layouts/OnboardingLayout";
import { GapPage } from "@/pages/GapPage";
import { HomeRedirect } from "@/pages/HomeRedirect";
import { OnboardingPage } from "@/pages/OnboardingPage";
import { PathPage } from "@/pages/PathPage";
import { ProfilePage } from "@/pages/ProfilePage";
import { ProgressPage } from "@/pages/ProgressPage";

export const router = createBrowserRouter([
  { path: "/", element: <HomeRedirect /> },
  { element: <OnboardingLayout />, children: [{ path: "/start", element: <OnboardingPage /> }] },
  {
    element: <AppLayout />,
    children: [
      { path: "/profile", element: <ProfilePage /> },
      { path: "/gap", element: <GapPage /> },
      { path: "/path", element: <PathPage /> },
      { path: "/progress", element: <ProgressPage /> },
      { path: "*", element: <HomeRedirect /> },
    ],
  },
]);
