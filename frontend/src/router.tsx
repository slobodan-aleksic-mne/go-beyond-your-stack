import { createBrowserRouter, Navigate } from "react-router";

import { AppLayout } from "@/layouts/AppLayout";
import { GapPage } from "@/pages/GapPage";
import { HistoryPage } from "@/pages/HistoryPage";
import { PathPage } from "@/pages/PathPage";
import { ProfilePage } from "@/pages/ProfilePage";

export const router = createBrowserRouter([
  {
    element: <AppLayout />,
    children: [
      { index: true, element: <Navigate to="/profile" replace /> },
      { path: "profile", element: <ProfilePage /> },
      { path: "gap", element: <GapPage /> },
      { path: "path", element: <PathPage /> },
      { path: "history", element: <HistoryPage /> },
      { path: "*", element: <Navigate to="/profile" replace /> },
    ],
  },
]);
