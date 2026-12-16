<script setup lang="ts">
import { computed, ref, watch, nextTick } from "vue";
import { useEventListener, usePreferredDark, useMediaQuery } from "@vueuse/core";
import { Button as Press } from "@ui-sdk/vue/button";
import {
  Check, CircleCheck, CircleDot, Layers, LockKeyhole, Monitor, Moon, Network, PanelRight, Sun, Waypoints,
  ArrowLeft, ArrowRight, ChevronDown, ChevronRight, CircleHelp, Clock3, ExternalLink, Filter,
  FlaskConical, GitBranch, Info, ListOrdered, Route, Search, X, TriangleAlert, Bot, CirclePause,
} from "@lucide/vue";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardTitle, CardDescription } from "@/components/ui/card";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Kbd } from "@/components/ui/kbd";
import { Separator } from "@/components/ui/separator";
import type { Host } from "../src/host";
import { navigate } from "../src/keyboard";
import Overlays from "./Overlays.vue";
import DependencyMap from "./components/DependencyMap.vue";
import AiDisclosure from "./components/AiDisclosure.vue";
import type {GraphNode} from "../../dist/observation.js";

const { host } = defineProps<{ host: Host }>();
const screen = host.screen;
const themes = { System: Monitor, Light: Sun, Dark: Moon };
const mode = defineModel<keyof typeof themes>("theme", { default: "System" });
const preferred = usePreferredDark();
const dark = computed(() => mode.value === "Dark" || (mode.value === "System" && preferred.value));
const narrow=useMediaQuery("(max-width: 800px), (max-height: 460px)")
const menu = ref(false)
const map=ref<InstanceType<typeof DependencyMap>>()
const frame=computed(()=>{void screen.value;return host.frame})
const observation=computed(()=>frame.value.observation)
const graph=computed(()=>observation.value.kind==="graph"?observation.value:undefined)
const nodes=computed(()=>graph.value?.nodes??[])
const edges=computed(()=>graph.value?.edges.declared??[])
const repository=computed(()=>observation.value.repository)
const short=(id:string)=>id.startsWith(repository.value+"#")?id.slice(repository.value.length):id
const root=computed(()=>observation.value.roots.map(short).join(", "))
const name=computed(()=>{const [org,repo]=repository.value.split("/");return repo?org+" / "+repo.charAt(0).toUpperCase()+repo.slice(1):repository.value})
const ordered=computed(()=>screen.value.lanes.flatMap(l=>l.rows.map(r=>String(r.facts.issueId))))
const index=computed(()=>new Map(nodes.value.map(n=>[n.id,n])))
const node=(id:string)=>index.value.get(id)!
const selection=computed(()=>frame.value.selected??"")
const selected=computed(()=>index.value.get(selection.value))
const incoming=(id:string)=>edges.value.filter(e=>e.to===id).map(e=>e.from)
const outgoing=(id:string)=>edges.value.filter(e=>e.from===id).map(e=>e.to)
const history=ref<string[]>([])
const open=ref(!narrow.value)
const details=ref<HTMLElement>()
const simulate=ref(false)
const isolated=ref("")
const filter=ref("")
const grouping=ref("Network")
const legend=computed(()=>[...new Set(nodes.value.map(n=>n.state))].sort())
const perspectives=[["e","Explore","explore",Network],["c","Critical path","critical",Route],["p","Plan","plan",ListOrdered]] as const
const metrics=computed(()=>graph.value?.metrics)
const critical=computed(()=>metrics.value?.weighted_critical_path??metrics.value?.critical_path??[])
const evidence=computed(()=>graph.value?.planning)
const proposal=computed(()=>{const p=evidence.value?.proposal;return p?.kind==="proposal"?p:undefined})
const step=computed(()=>proposal.value?.steps.find(s=>s.id===selection.value))
const position=(id:string)=>(proposal.value?.steps.findIndex(s=>s.id===id)??-1)+1
const preview=computed(()=>evidence.value?.previews.byFocus[selection.value])
const source=(id:string)=>({id,label:index.value.has(id)?short(id)+" · "+node(id).title:id.split("/").at(-1)??id,href:index.value.get(id)?.url??id})
const label=(state:string)=>state.charAt(0).toUpperCase()+state.slice(1)
const tint=(state:string)=>state==="open"?"text-chart-4":state==="blocked"?"text-destructive":"text-primary"
const symbol=(state:string)=>state==="open"?CircleDot:state==="blocked"?LockKeyhole:state==="parked"?CirclePause:CircleCheck
const field=(id:string)=>screen.value.fields.get("issue:"+id)!
const binding=(key:string)=>screen.value.shortcuts.get(key)
const invoke=(key:string)=>host.dispatch(binding(key)?.request)
const groups=computed(()=>["Network","Milestone","Status"])
const slice=computed(()=>{
 if(!isolated.value)return null
 const ids=new Set([isolated.value])
 for(const neighbors of [incoming,outgoing]){
   const queue=[isolated.value], visited=new Set(queue)
   for(const id of queue) for(const link of neighbors(id))if(!visited.has(link)){ids.add(link);visited.add(link);queue.push(link)}
 }
 return ids
})
const visible=computed(()=>ordered.value.filter(id=>(!filter.value||node(id).state===filter.value)&&(!slice.value||slice.value.has(id))))
const lanes=computed(()=>{
 const groups=new Map<string,{id:string,column:number|null}[]>()
 const ends=ordered.value.filter(id=>!outgoing(id).length)
 const last=ends.length===1?ends[0]:undefined
 const heading=last&&ordered.value.length>1?short(last)+" · "+node(last).title:"Dependency network"
 for(const id of visible.value){
  const n=node(id)
  const key=grouping.value==="Status"?label(n.state):grouping.value==="Milestone"?n.milestone??"No milestone":heading
  const items=groups.get(key)??[]
  items.push({id,column:n.wave})
  groups.set(key,items)
 }
 return Array.from(groups,([id,items])=>({id,label:id,items}))
})
const clear=()=>{filter.value="";isolated.value=""}
const prior=ref(false)
async function togglePreview(){simulate.value=!simulate.value;await nextTick();details.value?.querySelector('[role="status"]')?.scrollIntoView({block:"nearest"})}
function go(id:string){
 if(!visible.value.includes(id))clear()
 host.dispatch(field(id)?.request)
 open.value=true
 void nextTick(()=>map.value?.reveal(id))
}
function back(){
 const id=history.value.pop()
 if(id){prior.value=true;go(id)}
}
watch(selection,async(id,last)=>{
 if(!prior.value&&last)history.value.push(last)
 prior.value=false
 simulate.value=false
 if(!visible.value.includes(id))clear()
 await nextTick()
 details.value?.scrollTo(0,0)
})
useEventListener(host.target.ownerDocument,"keydown",e=>{
 if(menu.value||e.defaultPrevented||e.isComposing||e.ctrlKey||e.metaKey||e.altKey)return
 if(!screen.value.layer&&!document.querySelector('[role="dialog"], [role="menu"]')&&!(e.target instanceof HTMLInputElement)){
  const i=visible.value.indexOf(selection.value)
  const delta=["j","ArrowDown","l","ArrowRight"].includes(e.key)?1:["k","ArrowUp","h","ArrowLeft"].includes(e.key)?-1:0
  if(delta){
   e.preventDefault()
   const id=visible.value[i+delta]
   if(id){go(id);void nextTick(()=>host.target.querySelector<HTMLElement>('[data-map-item] [aria-pressed="true"]')?.focus({preventScroll:true}))}
   return
  }
  if(e.key==="Escape"&&narrow.value&&open.value){open.value=false;return}
  if(e.key===" "&&!(e.target instanceof HTMLButtonElement)){e.preventDefault();invoke("?");return}
 }
 navigate(host,e)
})
</script>
<template>
 <Card class="h-dvh gap-0 rounded-none bg-background py-0 text-sm tracking-tight ring-0" :class="{ dark }" data-bijou-node-id="explorer.root">
  <header class="flex shrink-0 items-center gap-2 border-b bg-card px-3 py-3 sm:gap-3 sm:px-6 sm:py-4">
   <Badge class="hidden size-11 rounded-xl sm:inline-flex"><Waypoints class="size-6!" /></Badge>
   <div class="mr-auto min-w-0">
    <CardTitle role="heading" aria-level="1" class="truncate text-base font-bold tracking-tight sm:text-xl">{{name}}</CardTitle>
    <CardDescription class="hidden truncate text-xs font-medium sm:block">{{repository}} · {{nodes.length}} issues in scope</CardDescription>
   </div>
   <Button variant="outline" aria-label="Find an issue" class="justify-start bg-muted/50 lg:w-72" @click="invoke('/')">
    <Search/><span class="hidden md:block">Find an issue…</span><Kbd class="ml-auto hidden border bg-card md:inline-flex">/</Kbd>
   </Button>
   <span class="hidden font-mono text-xs text-muted-foreground xl:inline">{{screen.artifactHash.slice(0,10)}}</span>
   <Button variant="secondary" size="sm" class="hidden rounded-lg bg-primary/10 text-xs text-primary lg:inline-flex" title="Capture scope and diagnostics" @click="invoke('d')">
    <Info/>{{root?"Rooted at "+root:"Repository"}}
   </Button>
   <DropdownMenu v-model:open="menu">
    <DropdownMenuTrigger as-child><Button variant="outline" size="icon" :aria-label="'Theme · '+mode"><component :is="themes[mode]"/></Button></DropdownMenuTrigger>
    <DropdownMenuContent align="end" :class="{dark}"><DropdownMenuGroup>
     <DropdownMenuItem v-for="(icon,name) in themes" :key="name" @select="mode=name"><component :is="icon"/>{{name}}<Check v-if="name===mode"/></DropdownMenuItem>
    </DropdownMenuGroup></DropdownMenuContent>
   </DropdownMenu>
  </header>
  <nav class="flex shrink-0 flex-wrap items-center gap-2 border-b bg-card px-2 py-2 sm:px-6 sm:py-3.5">
   <div role="group" aria-label="Perspective" class="mr-auto flex gap-1 rounded-xl border bg-muted/50 p-1">
    <Button v-for="[key,title,id,icon] in perspectives" :key="key" :variant="frame.perspective===id?'default':'ghost'" size="sm" class="px-3 font-semibold sm:px-4"
     :aria-label="title" :aria-pressed="frame.perspective===id" :title="title+' ('+key+')'" @click="invoke(key)">
      <component :is="icon"/><span :class="id!==frame.perspective?'hidden sm:inline':''">{{title}}</span>
    </Button>
   </div>
   <slot name="mode"/>
   <Separator orientation="vertical" class="mx-1 hidden h-6! self-center lg:block"/>
   <DropdownMenu v-for="kind in ['Group by','Filter']" :key="kind">
    <DropdownMenuTrigger as-child>
     <Button variant="outline" class="hidden sm:inline-flex" :aria-label="kind"><component :is="kind==='Group by'?Layers:Filter"/>
      <span class="hidden lg:block">{{kind==='Group by'?grouping:filter?label(filter):'All groups'}}</span><ChevronDown/>
     </Button>
    </DropdownMenuTrigger>
    <DropdownMenuContent align="end" :class="{dark}"><DropdownMenuGroup>
     <DropdownMenuItem v-for="opt in kind==='Group by'?groups:['',...legend]" :key="opt" @select="kind==='Group by'?grouping=opt:filter=opt">
      {{label(opt)||"All groups"}}<Check v-if="opt===(kind==='Group by'?grouping:filter)"/>
     </DropdownMenuItem>
    </DropdownMenuGroup></DropdownMenuContent>
   </DropdownMenu>
  </nav>
  <div class="relative flex min-h-0 flex-1">
   <section class="flex min-w-0 flex-1 flex-col">
    <div class="flex h-12 shrink-0 items-center gap-2 overflow-auto border-b bg-card px-3 sm:px-5">
     <Button v-for="s in legend" :key="s" size="sm" :variant="filter===s?'secondary':'ghost'" class="gap-1.5 px-2 text-xs font-semibold"
      :aria-pressed="filter===s" @click="filter=filter===s?'':s">
      <component :is="symbol(s)" :class="tint(s)"/><span :class="tint(s)">{{label(s)}}</span>
      <span class="font-mono">{{nodes.filter(n=>n.state===s).length}}</span>
     </Button>
     <Button v-if="isolated||filter" size="sm" variant="secondary" @click="clear">{{isolated?"Focused on "+short(isolated):"Clear filter"}}<X/></Button>
     <Badge v-if="frame.perspective==='critical'" variant="secondary">{{critical.length}} tasks · {{metrics?.weighted_critical_path_hours??"Unknown"}} h weighted</Badge>
     <Badge v-if="frame.perspective==='plan'&&proposal"><Bot aria-label="AI"/>{{proposal.author}} · Proposed order</Badge>
     <Button v-if="!open" class="ml-auto" variant="ghost" size="sm" aria-label="Show task details" @click="open=true"><PanelRight/>Details</Button>
    </div>
    <div class="min-h-0 flex-1">
     <DependencyMap ref="map" :lanes :edges :selected="selection" :highlighted="frame.perspective==='critical'?critical:[]"
      data-explorer-board tabindex="-1" role="region" aria-label="Issues">
      <template #node="{id}">
       <div class="size-full rounded-xl bg-card">
       <Button as-child variant="outline" class="flex size-full flex-col items-stretch justify-center gap-2 rounded-xl border p-3.5 text-left whitespace-normal shadow-sm transition-colors"
        :class="[id===selection?'border-primary! bg-card! outline-1! outline-primary! ring-6! ring-primary/12! ring-offset-0!':node(id).state==='open'?'border-chart-4/45 bg-chart-4/5 dark:bg-chart-4/5':node(id).state==='blocked'?'border-destructive/35 bg-destructive/4 dark:bg-destructive/5':'bg-card',
        frame.perspective==='critical'&&!critical.includes(id)&&selection!==id?'opacity-50':'']">
        <Press v-bind="host.control(field(id))" type="button" :aria-pressed="selection===id" :title="node(id).title??id" @click="open=true">
         <span class="flex w-full items-center gap-1.5 font-semibold">
          <span class="mr-auto font-mono text-sm text-muted-foreground">{{short(id)}}</span>
          <TriangleAlert v-if="node(id).opaque||node(id).untrusted" aria-label="Issue warning"/>
          <span v-if="frame.perspective==='plan'&&position(id)" class="inline-flex items-center gap-1 text-xs text-primary"><Bot aria-label="AI"/>Step {{position(id)}}</span>
          <span v-else class="inline-flex items-center gap-1 text-xs" :class="tint(node(id).state)"><component :is="symbol(node(id).state)"/>{{label(node(id).state)}}</span>
         </span>
         <span class="line-clamp-2 w-full text-base leading-5 font-bold tracking-tight">{{node(id).title}}</span>
        </Press>
       </Button>
       </div>
      </template>
      <template #empty><Button class="m-5" @click="clear">Show all issues</Button></template>
     </DependencyMap>
    </div>
    <footer class="flex h-10 shrink-0 items-center gap-3 border-t bg-card px-4 text-xs font-medium">
     <span>{{visible.length===nodes.length?'':visible.length+' of '}}{{nodes.length}} {{root?'nodes':'issues'}}</span>
     <span class="hidden items-center gap-1.5 text-muted-foreground lg:flex">Declared prerequisite <ArrowRight class="size-4"/> dependent</span>
     <span class="ml-auto hidden items-center gap-1.5 text-muted-foreground md:flex"><Kbd>h j k l</Kbd> Move <Kbd>Space</Kbd> Shortcuts <Kbd>Esc</Kbd> Commands</span>
     <Button variant="ghost" size="icon-sm" aria-label="Help" @click="invoke('?')"><CircleHelp/></Button>
     <Button variant="ghost" size="icon-sm" aria-label="Diagnostics" @click="invoke('d')"><Info/></Button>
    </footer>
   </section>
   <aside v-if="open&&selected" data-bijou-node-id="inspector" aria-label="Inspector" class="flex min-h-0 shrink-0 flex-col border-l bg-card"
    :class="narrow?'absolute inset-y-0 right-0 z-10 w-full max-w-96 shadow-lg':'w-90'">
    <div class="flex h-12 shrink-0 items-center gap-2 border-b px-4">
     <Button variant="ghost" size="icon-sm" aria-label="Back to previous issue" :disabled="!history.length" @click="back"><ArrowLeft/></Button>
     <h2 class="mr-auto text-base font-semibold">Task details</h2>
     <Button variant="ghost" size="icon-sm" aria-label="Hide task details" @click="open=false"><component :is="narrow?X:PanelRight"/></Button>
    </div>
    <div ref="details" aria-live="polite" class="min-h-0 flex-1 space-y-4 overflow-auto overscroll-contain p-5 text-sm leading-relaxed sm:p-6">
     <div class="flex items-center gap-3 font-semibold">
      <span class="font-mono">{{short(selection)}}</span>
      <span class="inline-flex items-center gap-1" :class="tint(selected.state)"><component :is="symbol(selected.state)" class="size-4"/>{{label(selected.state)}}</span>
      <span class="ml-auto inline-flex items-center gap-1 text-xs font-medium text-muted-foreground"><Clock3 class="size-3.5"/>{{selected.sizeHours==null?'Unestimated':selected.sizeHours+'h'}}</span>
     </div>
     <h2 class="text-xl leading-snug font-bold tracking-tight">{{selected.title}}</h2>
     <Card v-if="proposal&&step" class="gap-2.5 rounded-xl bg-primary/12 p-3.5 text-sm font-medium shadow-none ring-0">
      <div class="flex items-center gap-2 font-bold text-primary">
       <AiDisclosure :dark :subject="'Recommendation for '+short(selection)" :provenance="proposal.author+' · '+screen.artifactHash.slice(0,10)+' · '+proposal.uncertainty"
        :explanation="step.why" :evidence="step.sources.map(source)" :claims="step.claims.map(c=>({claim:c.claim,sources:c.sources.map(source)}))" :next-action="proposal.next_action"/>
       {{proposal.author}} · Step {{position(selection)}}
      </div>
      <p class="leading-relaxed">{{step.why}}</p>
      <p v-for="c in step.claims" :key="c.claim" class="text-sm">{{c.claim}}
       <Button v-for="s in c.sources" :key="s" as-child variant="link" size="sm" class="h-auto p-0 text-xs">
        <a v-if="s.startsWith('https://github.com/')" :href="s" target="_blank" rel="noopener noreferrer">Source<ExternalLink/></a>
        <span v-else>{{short(s)}}</span>
       </Button>
      </p>
      <p class="text-xs leading-relaxed text-muted-foreground">Goal · {{proposal.objective}}</p>
      <p class="font-mono text-xs text-muted-foreground">Matches {{screen.artifactHash.slice(0,10)}} · live status unchecked</p>
     </Card>
     <p v-if="frame.perspective==='critical'" class="font-medium text-primary">{{critical.includes(selection)?'On the critical path':'Outside the critical path'}} · {{critical.length}} tasks · {{metrics?.weighted_critical_path_hours}} h including defaults</p>
     <p v-if="selected.opaque||selected.untrusted" class="text-destructive"><TriangleAlert class="inline size-4"/> This issue has incomplete Taskalisk metadata. Review its issue body before planning work.</p>
     <p class="text-muted-foreground">{{ graph?.frontier.includes(selection)?'On the compiled frontier.':incoming(selection).length?'Check open prerequisites and the recorded status.':'Check the recorded status.'}}</p>
     <div class="space-y-2 text-xs font-semibold">
      <div class="flex items-center gap-1.5"><Layers class="size-4"/>{{repository}}</div>
      <p v-if="selected.wave!==null">Wave {{selected.wave}}{{selected.rank!==null?' · Frontier rank '+selected.rank:''}}</p>
      <p v-if="selected.milestone">Milestone · {{selected.milestone}}</p>
      <p v-if="graph?.batch.includes(selection)" class="flex items-center gap-1.5 text-chart-4"><CircleCheck class="size-4"/>Selected in the compiled batch</p>
     </div>
     <Button v-if="preview" variant="outline" class="w-full" :aria-expanded="simulate" @click="togglePreview"><FlaskConical/>What if I finish {{short(selection)}}?</Button>
     <Card v-if="preview&&simulate" role="status" class="gap-2 p-3 text-sm">
      <CardTitle>Taskalisk completion preview</CardTitle>
      <div v-for="r in preview.successors.items" :key="r.id">
       <span class="font-semibold">{{short(r.id)}} · {{r.after_completion==='unblocked'?'Dependency-ready':r.after_completion==='held'?'Held':'Still blocked'}}</span>
       <p v-if="r.remaining_blockers.items.length">Still needs {{r.remaining_blockers.items.map(short).join(', ')}}</p>
       <p v-if="r.hold_reasons.length">{{r.hold_reasons.join(', ')}}</p>
      </div>
      <p v-if="!preview.successors.items.length">No captured dependents.</p>
      <CardDescription class="text-xs">Nothing dispatched. {{preview.successors.coverage==='unknown'||preview.successors.truncated?'The capture may be incomplete.':''}}</CardDescription>
     </Card>
     <template v-for="[title,ids] in ([['Prerequisites',incoming(selection)],['Dependents',outgoing(selection)]] as const)" :key="title">
      <div v-if="ids.length">
       <Separator class="mb-4"/>
       <h3 class="mb-2 font-semibold">{{title}} <span class="ml-1 font-mono text-xs text-muted-foreground">{{ids.length}}</span></h3>
       <Button v-for="id in ids" :key="id" variant="ghost" class="h-auto w-full items-start justify-start px-0 py-2 text-left text-sm whitespace-normal" @click="go(id)">
        <component :is="symbol(node(id).state)" :class="tint(node(id).state)" class="mt-0.5"/>
        <span><span class="mr-1 font-mono text-xs text-muted-foreground">{{short(id)}}</span>{{node(id).title}}</span>
        <ChevronRight class="ml-auto self-center"/>
       </Button>
      </div>
     </template>
     <Button variant="outline" class="w-full" @click="isolated=isolated?'':selection"><GitBranch/>{{isolated?'Show entire graph':'Isolate connections'}}</Button>
    </div>
    <div v-if="selected.url" class="border-t p-4"><Button as-child size="lg" class="w-full"><a :href="selected.url" target="_blank" rel="noopener noreferrer">Open issue on GitHub <ExternalLink/></a></Button></div>
   </aside>
  </div>
 </Card>
 <Overlays :host :dark/>
</template>
