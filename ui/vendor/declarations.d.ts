// Only the symbols exported by these offline ESM bundles are available.
// The route declarations describe Ethereum's use of React Router v6.
declare module "*vendor/react-router-dom.mjs" {
    import type { AnchorHTMLAttributes, ReactElement, ReactNode } from "react";

    export interface RouteObject {
        path: string;
        element: ReactNode;
        children?: RouteObject[];
    }
    export interface Router {
        readonly state: { location: { pathname: string; hash: string } };
        navigate(path: string, options?: { replace?: boolean }): Promise<void>;
        dispose(): void;
    }
    export function createBrowserRouter(routes: RouteObject[]): Router;
    export function createMemoryRouter(routes: RouteObject[], options?: { initialEntries?: string[] }): Router;
    export function RouterProvider(props: { router: Router; future?: { v7_startTransition?: boolean } }): ReactElement | null;
    export function Outlet(): ReactElement | null;
    export function NavLink(props: Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href"> & { to: string; end?: boolean }): ReactElement;
    export function Link(props: Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href"> & { to: string }): ReactElement;
    export function useParams(): Readonly<Record<string, string | undefined>>;
    export function useSearchParams(): [URLSearchParams, (params: URLSearchParams) => void];
    export function useMatch(path: string): { pathname: string; params: Record<string, string | undefined> } | null;
    export function useLocation(): Readonly<{ pathname: string; search: string; hash: string }>;
    export function useNavigate(): (path: string, options?: { replace?: boolean }) => void;
}

declare module "*vendor/noble--hashes--sha3.mjs" {
    export function keccak_256(input: Uint8Array | string): Uint8Array;
}
