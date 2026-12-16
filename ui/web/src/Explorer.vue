<script setup lang="ts">
import { computed, ref } from "vue";
import { useEventListener, usePreferredDark } from "@vueuse/core";
import { Button as Press } from "@ui-sdk/vue/button";
import {
  Check, CircleCheck, CircleDot, Layers, LockKeyhole, Monitor, Moon, Network, PanelRight, Sun, Waypoints,
} from "@lucide/vue";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
} from "@/components/ui/card";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Kbd } from "@/components/ui/kbd";
import { Separator } from "@/components/ui/separator";
import type { Host } from "./host";
import type { Field } from "./scene";
import { navigate } from "./keyboard";
import Overlays from "./Overlays.vue";
import Keys from "./Keys.vue";

const { host } = defineProps<{ host: Host }>();
const screen = host.screen;
const themes = { System: Monitor, Light: Sun, Dark: Moon };
const mode = ref<keyof typeof themes>("System");
const preferred = usePreferredDark();
const dark = computed(() => mode.value === "Dark" || (mode.value === "System" && preferred.value));
const menu = ref(false);
const scope = computed(() => screen.value.fields.get("scope"));
const inspector = computed(() => screen.value.fields.get("selection"));
const selected = computed(() => screen.value.fields.get("issue:" + inspector.value?.facts.issueId));
const repository = computed(() => screen.value.repository);
const name = computed(() => {
  const [owner, repo] = repository.value.split("/");
  return repo ? owner + " / " + repo.charAt(0).toUpperCase() + repo.slice(1) : repository.value;
});
function reference(row: Field) {
  const id = String(row.facts.issueId);
  return id.toLowerCase().startsWith(repository.value.toLowerCase() + "#") ? id.slice(repository.value.length) : id;
}
const footer = computed(() => screen.value.fields.get("focus"));
const palette = computed(() => screen.value.hints.filter(hint => hint.facts.key === "/"));
const toolbar = computed(() => screen.value.hints.filter(hint => ["v", "d", "?"].includes(String(hint.facts.key))));
const rest = computed(() => screen.value.hints.filter(hint => !toolbar.value.includes(hint) && !palette.value.includes(hint)));
const title = (row: Field) => row.label.split(" · ").slice(row.facts.state ? 2 : 1).join(" · ");
const symbols = new Map([["open", CircleDot], ["blocked", LockKeyhole], ["done", CircleCheck]]);

useEventListener(host.target.ownerDocument, "keydown", event => {
  if (!menu.value) navigate(host, event);
});
</script>

<template>
  <Card class="explorer" :class="{ dark }" data-bijou-node-id="explorer.root">
    <CardHeader class="identity">
      <Badge class="mark"><Waypoints aria-hidden="true" /></Badge>
      <CardContent class="brand">
        <CardTitle role="heading" aria-level="1">{{ name }}</CardTitle>
        <CardDescription v-if="scope" v-bind="scope.attrs">{{ scope.label }}</CardDescription>
      </CardContent>
      <Keys v-if="!screen.layer" :host :hints="palette" />
      <Badge variant="secondary" class="snapshot">{{ screen.artifactHash.slice(0, 10) }}</Badge>
      <DropdownMenu v-model:open="menu">
        <DropdownMenuTrigger as-child>
          <Button variant="outline" size="icon-lg" :aria-label="'Theme · ' + mode">
            <component :is="themes[mode]" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" :class="{ dark }">
          <DropdownMenuGroup>
            <DropdownMenuItem
              v-for="(icon, name) in themes" :key="name" :text-value="name"
              @select="mode = name"
            >
              <component :is="icon" />{{ name }}<Check v-if="mode === name" aria-label="Selected" />
            </DropdownMenuItem>
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>
    </CardHeader>

    <CardHeader class="controls">
      <Badge><Network />Explore</Badge>
      <Keys v-if="!screen.layer" :host :hints="toolbar" />
    </CardHeader>

    <CardContent class="workspace">
      <CardContent tabindex="-1" data-explorer-board :data-view="host.frame.view" role="region" aria-label="Issues">
        <CardTitle v-if="screen.fields.has('empty')" data-bijou-node-id="empty">
          {{ screen.fields.get("empty")?.label }}
        </CardTitle>
        <Card v-for="group in screen.lanes" :key="group.id" class="lane" :data-bijou-node-id="group.id">
          <CardHeader>
            <CardTitle v-bind="group.heading.attrs" role="heading" aria-level="2">
              {{ group.heading.label }} <Badge variant="secondary">{{ group.rows.length }}</Badge>
            </CardTitle>
            <Separator />
          </CardHeader>
          <CardContent class="issues">
            <Button v-for="row in group.rows" :key="row.id" as-child variant="outline">
              <Press
                v-bind="host.control(row)"
                :disabled="!row.request"
                :aria-label="row.label.replace(/^> /, '')"
                :aria-pressed="row.facts.selected === true"
                :data-status="row.facts.state"
              >
                <Badge variant="ghost" class="issue-id">
                  <Check v-if="row.facts.selected" aria-hidden="true" />{{ reference(row) }}
                </Badge>
                <Badge v-if="row.facts.state" variant="ghost" class="status">
                  <component :is="symbols.get(String(row.facts.state)) ?? CircleDot" />
                  {{ row.facts.state }}
                </Badge>
                <Badge variant="ghost" class="issue-title">{{ title(row) }}</Badge>
              </Press>
            </Button>
          </CardContent>
        </Card>
        <Card v-if="!screen.layer && screen.group('diagnostics').length" data-bijou-node-id="diagnostics">
          <CardHeader><CardTitle role="heading" aria-level="2">Diagnostics</CardTitle></CardHeader>
          <CardContent v-for="row in screen.group('diagnostics')" :key="row.id" v-bind="row.attrs">
            {{ row.label }}
          </CardContent>
        </Card>
      </CardContent>

      <Card class="inspector" role="complementary" aria-label="Inspector" data-bijou-node-id="inspector">
        <CardHeader>
          <PanelRight aria-hidden="true" />
          <CardTitle role="heading" aria-level="2">Task details</CardTitle>
        </CardHeader>
        <CardContent aria-live="polite">
          <CardContent
            v-if="inspector" v-bind="inspector.attrs" class="selection"
            role="group" :aria-label="inspector.label" :data-status="selected?.facts.state"
          >
            <template v-if="selected">
              <CardHeader>
                <Badge variant="ghost" class="issue-id">{{ reference(selected) }}</Badge>
                <Badge v-if="selected.facts.state" variant="ghost" class="status">
                  <component :is="symbols.get(String(selected.facts.state)) ?? CircleDot" />
                  {{ selected.facts.state }}
                </Badge>
              </CardHeader>
              <CardTitle>{{ title(selected) }}</CardTitle>
              <CardDescription><Layers /> {{ selected.facts.issueId }}</CardDescription>
            </template>
            <CardTitle v-else>{{ inspector.label }}</CardTitle>
          </CardContent>
          <template v-for="detail in screen.group('dependencies')" :key="detail.id">
            <Separator />
            <CardDescription v-bind="detail.attrs">{{ detail.label }}</CardDescription>
          </template>
          <template v-for="group in screen.readouts" :key="group.id">
            <Separator />
            <CardTitle :data-bijou-node-id="group.id">{{ group.label }}</CardTitle>
            <CardDescription v-for="row in group.items" :key="row.id" v-bind="row.attrs">
              {{ row.label }}
            </CardDescription>
          </template>
        </CardContent>
      </Card>
    </CardContent>
    <CardFooter data-bijou-node-id="footer">
      <CardDescription v-if="footer" v-bind="footer.attrs">{{ footer.label }}</CardDescription>
      <CardDescription v-if="!screen.layer" class="movement"><Kbd>h j k l</Kbd> Move</CardDescription>
      <CardDescription v-if="palette.length" class="movement"><Kbd>Esc</Kbd> Palette</CardDescription>
      <Keys v-if="!screen.layer" :host :hints="rest" />
    </CardFooter>
  </Card>
  <Overlays :host :dark />
</template>
