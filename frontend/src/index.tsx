import { faEyeSlash } from '@fortawesome/free-solid-svg-icons';
import { Extension, ExtensionContext } from 'shared';
import { attachHiddenListLoader, isHiddenOnCurrentServer } from './hidden.ts';
import TabVisibilityPage from './TabVisibilityPage.tsx';

class DevTylerbravinTabvisibilityExtension extends Extension {
  public cardConfigurationPage: React.FC | null = null;
  public cardComponent: React.FC | null = null;

  public initialize(ctx: ExtensionContext): void {
    ctx.extensionRegistry.enterRoutes((routes) =>
      routes
        .addAdminRoute({
          name: () => 'Tab Visibility',
          icon: faEyeSlash,
          path: '/tab-visibility',
          element: TabVisibilityPage,
          permission: ['nests.read'],
          category: 'eggs',
        })
        // Every server tab, the panel's own and other extensions', gets one more check: is
        // it hidden on this server? Entries are replaced rather than changed in place,
        // because the panel runs interceptors each time it builds a route list.
        .addServerRouteInterceptor((list) => {
          for (let i = 0; i < list.length; i++) {
            const route = list[i];
            const ownFilter = route.filter;
            list[i] = {
              ...route,
              filter: () => (!ownFilter || ownFilter()) && !isHiddenOnCurrentServer(route.path),
            };
          }
        }),
    );

    ctx.extensionRegistry.enterEvents((events) =>
      events.enterApi((api) => api.requestHandlers.addHandler((event) => attachHiddenListLoader(event.data))),
    );
  }
}

export default new DevTylerbravinTabvisibilityExtension();
