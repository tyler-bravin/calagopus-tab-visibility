import type { ServerRouteDefinition } from 'shared';
import { faRotateLeft, faSave } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/react-fontawesome';
import { Group, Table, Text } from '@mantine/core';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, useMemo, useState } from 'react';
import { axiosInstance, httpErrorToHuman } from '@/api/axios.ts';
import Button from '@/elements/buttons/Button.tsx';
import { AdminCan } from '@/elements/Can.tsx';
import AdminContentContainer from '@/elements/containers/AdminContentContainer.tsx';
import Icon from '@/elements/data-display/Icon.tsx';
import Alert from '@/elements/feedback/Alert.tsx';
import Spinner from '@/elements/feedback/Spinner.tsx';
import MultiSelect from '@/elements/input/MultiSelect.tsx';
import TextInput from '@/elements/input/TextInput.tsx';
import { resolveString } from '@/lib/lazy.ts';
import { useKeyboardShortcut } from '@/plugins/useKeyboardShortcuts.ts';
import { useToast } from '@/providers/ToastProvider.tsx';
import './app.css';

const API = '/api/admin/extensions/dev.tylerbravin.tabvisibility/rules';

interface Rule {
  path: string;
  nests: string[];
  except_eggs: string[];
}

interface Nest {
  uuid: string;
  name: string;
  eggs: { uuid: string; name: string }[];
}

interface RulesResponse {
  rules: Rule[];
  nests: Nest[];
}

interface Tab {
  path: string;
  name: string;
  route: ServerRouteDefinition;
}

type RuleMap = Record<string, { nests: string[]; exceptEggs: string[] }>;

const toMap = (rules: Rule[]): RuleMap =>
  Object.fromEntries(rules.map((r) => [r.path, { nests: r.nests, exceptEggs: r.except_eggs }]));

const toRules = (map: RuleMap): Rule[] =>
  Object.entries(map)
    .filter(([, r]) => r.nests.length > 0 || r.exceptEggs.length > 0)
    .map(([path, r]) => ({ path, nests: r.nests, except_eggs: r.exceptEggs }));

const sameRules = (a: RuleMap, b: RuleMap) => {
  const key = (m: RuleMap) =>
    JSON.stringify(
      toRules(m)
        .map((r) => ({ ...r, nests: [...r.nests].sort(), except_eggs: [...r.except_eggs].sort() }))
        .sort((x, y) => x.path.localeCompare(y.path)),
    );
  return key(a) === key(b);
};

/** Every named server tab: the panel's own and the ones extensions add. */
function useServerTabs(): Tab[] | null {
  const [tabs, setTabs] = useState<Tab[] | null>(null);

  useEffect(() => {
    import('@/routers/routes/serverRoutes.ts').then((module) => {
      const routes: ServerRouteDefinition[] = [
        ...module.default,
        ...window.extensionContext.extensionRegistry.routes.serverRoutes,
      ];
      const seen = new Set<string>();
      const list: Tab[] = [];
      for (const route of routes) {
        if (!route.name || seen.has(route.path)) continue;
        seen.add(route.path);
        list.push({ path: route.path, name: resolveString(route.name), route });
      }
      setTabs(list);
    });
  }, []);

  return tabs;
}

export default function TabVisibilityPage() {
  const { addToast } = useToast();
  const queryClient = useQueryClient();
  const tabs = useServerTabs();
  const [search, setSearch] = useState('');
  const [draft, setDraft] = useState<RuleMap>({});
  const [saving, setSaving] = useState(false);

  const { data, error, isLoading } = useQuery({
    queryKey: ['dev.tylerbravin.tabvisibility', 'rules'],
    queryFn: async () => (await axiosInstance.get<RulesResponse>(API)).data,
  });

  const saved = useMemo(() => toMap(data?.rules ?? []), [data]);
  useEffect(() => setDraft(saved), [saved]);

  const dirty = !sameRules(draft, saved);

  const nestOptions = useMemo(() => (data?.nests ?? []).map((n) => ({ value: n.uuid, label: n.name })), [data]);
  const eggOptions = useMemo(
    () =>
      (data?.nests ?? [])
        .filter((n) => n.eggs.length > 0)
        .map((n) => ({ group: n.name, items: n.eggs.map((e) => ({ value: e.uuid, label: e.name })) })),
    [data],
  );

  // Rules for tabs that no longer exist (an extension was removed) are still listed, so
  // they can be cleared.
  const rows = useMemo(() => {
    const known = tabs ?? [];
    const orphans = Object.keys(draft)
      .filter((path) => !known.some((t) => t.path === path))
      .map((path) => ({ path, name: 'Removed tab', route: null }));
    const query = search.trim().toLowerCase();
    return [...known, ...orphans].filter(
      (t) => !query || t.name.toLowerCase().includes(query) || t.path.toLowerCase().includes(query),
    );
  }, [tabs, draft, search]);

  const update = (path: string, change: Partial<{ nests: string[]; exceptEggs: string[] }>) =>
    setDraft((current) => {
      const rule = { nests: current[path]?.nests ?? [], exceptEggs: current[path]?.exceptEggs ?? [], ...change };
      return { ...current, [path]: rule };
    });

  const save = async () => {
    if (!dirty || saving) return;
    setSaving(true);
    try {
      const { data: result } = await axiosInstance.put<{ rules: Rule[] }>(API, { rules: toRules(draft) });
      queryClient.setQueryData<RulesResponse>(['dev.tylerbravin.tabvisibility', 'rules'], (old) =>
        old ? { ...old, rules: result.rules } : old,
      );
      addToast('Tab visibility saved. Open server pages update when they are next loaded.', 'success');
    } catch (err) {
      addToast(httpErrorToHuman(err), 'error');
    } finally {
      setSaving(false);
    }
  };

  useKeyboardShortcut('s', () => save(), { id: 'general.save', deps: [draft, saved, saving] });

  return (
    <AdminContentContainer
      title='Tab Visibility'
      subtitle='Choose which nests each server tab shows on, and hide it on specific eggs. Tabs without a rule show everywhere.'
      contentRight={
        <AdminCan action='settings.update'>
          <Group gap='sm'>
            <Button
              variant='default'
              leftSection={<FontAwesomeIcon icon={faRotateLeft} />}
              disabled={!dirty || saving}
              onClick={() => setDraft(saved)}
            >
              Discard
            </Button>
            <Button leftSection={<FontAwesomeIcon icon={faSave} />} disabled={!dirty} loading={saving} onClick={save}>
              Save
            </Button>
          </Group>
        </AdminCan>
      }
    >
      <Alert color='blue' mb='md'>
        This only tidies the sidebar. A hidden tab can still be opened by typing its address, so use permissions to stop
        people using a feature.
      </Alert>

      {error ? (
        <Alert color='red'>{httpErrorToHuman(error)}</Alert>
      ) : isLoading || !tabs ? (
        <Spinner.Centered />
      ) : (
        <>
          <TextInput
            mb='md'
            placeholder='Search tabs'
            value={search}
            onChange={(e) => setSearch(e.currentTarget.value)}
          />
          <Table className='tb-tab-visibility' verticalSpacing='sm' highlightOnHover>
            <Table.Thead>
              <Table.Tr>
                <Table.Th>Tab</Table.Th>
                <Table.Th>Show only on these nests</Table.Th>
                <Table.Th>Hide on these eggs</Table.Th>
              </Table.Tr>
            </Table.Thead>
            <Table.Tbody>
              {rows.map((tab) => {
                const rule = draft[tab.path];
                const limited = !!rule && (rule.nests.length > 0 || rule.exceptEggs.length > 0);
                return (
                  <Table.Tr key={tab.path}>
                    <Table.Td>
                      <Group gap='sm' wrap='nowrap'>
                        <span className='tb-tab-visibility__icon'>
                          {tab.route?.icon ? <Icon icon={tab.route.icon} /> : null}
                        </span>
                        <div>
                          <Text size='sm' fw={500} c={limited ? undefined : 'dimmed'}>
                            {tab.name}
                          </Text>
                          <Text size='xs' c='dimmed' ff='monospace'>
                            {tab.path}
                          </Text>
                        </div>
                      </Group>
                    </Table.Td>
                    <Table.Td>
                      <MultiSelect
                        data={nestOptions}
                        value={rule?.nests ?? []}
                        onChange={(nests) => update(tab.path, { nests })}
                        placeholder={rule?.nests.length ? undefined : 'Every nest'}
                        searchable
                        clearable
                      />
                    </Table.Td>
                    <Table.Td>
                      <MultiSelect
                        data={eggOptions}
                        value={rule?.exceptEggs ?? []}
                        onChange={(exceptEggs) => update(tab.path, { exceptEggs })}
                        placeholder={rule?.exceptEggs.length ? undefined : 'No exceptions'}
                        searchable
                        clearable
                      />
                    </Table.Td>
                  </Table.Tr>
                );
              })}
            </Table.Tbody>
          </Table>
        </>
      )}
    </AdminContentContainer>
  );
}
