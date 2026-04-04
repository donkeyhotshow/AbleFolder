import { createBrowserRouter } from 'react-router-dom';
import { AppLayout } from '../layouts/AppLayout';
import { LibraryView } from '../views/LibraryView';
import { ProjectDetailView } from '../views/ProjectDetailView';
import { SettingsView } from '../views/SettingsView';
import { CollectionsView } from '../views/CollectionsView';
import { CollectionDetailView } from '../views/CollectionDetailView';
import { PluginsLibraryView } from '../views/PluginsLibraryView';
import { AmxdLibraryView } from '../views/AmxdLibraryView';
import { HealthDashboardView } from '../views/HealthDashboardView';
import { WrappedView } from '../views/WrappedView';

export const router = createBrowserRouter([
  {
    path: '/',
    element: <AppLayout />,
    children: [
      { index: true, element: <LibraryView /> },
      { path: 'project/:id', element: <ProjectDetailView /> },
      { path: 'collections', element: <CollectionsView /> },
      { path: 'collections/:id', element: <CollectionDetailView /> },
      { path: 'plugins', element: <PluginsLibraryView /> },
      { path: 'amxd', element: <AmxdLibraryView /> },
      { path: 'health', element: <HealthDashboardView /> },
      { path: 'wrapped', element: <WrappedView /> },
      { path: 'settings', element: <SettingsView /> },
    ],
  },
]);
