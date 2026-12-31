import { Plus, RotateCcw } from "lucide-react";
import { useState } from "react";
import { BandEditor } from "@/components/band-editor";
import { bandLabel, EqGraph } from "@/components/eq-graph";
import { ImportButton } from "@/components/import-button";
import { ProfileDialog } from "@/components/profile-dialog";
import { ProfileTile, presetName, Tile } from "@/components/profile-tile";
import { Button } from "@/components/ui/button";
import { Card, CardTitle, Value } from "@/components/ui/card";
import { Slider } from "@/components/ui/slider";
import { Switch } from "@/components/ui/switch";
import { type Dynamics, type EqBand, PD200W_PRESETS, PRESETS, type Reverb } from "@/lib/bindings";
import { useDraft } from "@/lib/draft";
import { featuresOf, modelOf } from "@/lib/features";
import { formatDb, formatHz } from "@/lib/format";
import { useApply, useApplyEq, useSnapshot } from "@/lib/queries";
import { toneOf } from "@/lib/snapshot";
import { cn, num } from "@/lib/utils";
import { m } from "@/paraglide/messages";

const PRESET_LIST = PRESETS as unknown as { id: string; eq: EqBand[] }[];
const PD200W_PRESET_LIST = PD200W_PRESETS as unknown as { id: string; eq: EqBand[] }[];

function DynamicsCard({
  id,
  title,
  hint,
  scale,
  value,
  min,
  disabled,
  onSend,
}: {
  id: string;
  title: string;
  hint: string;
  scale: string;
  value: Dynamics;
  min: number;
  disabled: boolean;
  onSend: (d: Dynamics) => Promise<unknown>;
}) {
  const draft = useDraft(num(value.thresholdDb), (v) => onSend({ ...value, thresholdDb: v }), { ms: 120 });
  return (
    <Card className="gap-2">
      <div className="flex items-center gap-2.5">
        <Switch
          id={`${id}-on`}
          checked={value.enabled}
          disabled={disabled}
          aria-label={title}
          onCheckedChange={(on) => void onSend({ ...value, enabled: on }).catch(() => {})}
        />
        <CardTitle>
          <label htmlFor={id}>{title}</label>
        </CardTitle>
        <span className="text-xs text-muted-foreground max-sm:hidden">{hint}</span>
        <Value>{formatDb(draft.value, { digits: 0 })}</Value>
      </div>
      <Slider
        id={id}
        aria-label={title}
        min={min}
        max={0}
        step={1}
        disabled={disabled || !value.enabled}
        value={draft.value}
        onValueChange={draft.change}
        onValueCommit={draft.commit}
      />
      <div className="flex justify-between text-[11px] text-muted-foreground">
        <span>{formatDb(min, { digits: 0 })}</span>
        <span>{scale}</span>
        <span>0 dB</span>
      </div>
    </Card>
  );
}

function ReverbCard({
  value,
  disabled,
  onSend,
}: {
  value: Reverb;
  disabled: boolean;
  onSend: (r: Reverb) => Promise<unknown>;
}) {
  const draft = useDraft(value.level, (v) => onSend({ ...value, level: v }), { ms: 120 });
  return (
    <Card className="gap-2">
      <div className="flex items-center gap-2.5">
        <Switch
          id="reverb-on"
          checked={value.enabled}
          disabled={disabled}
          aria-label={m.sound_reverb()}
          onCheckedChange={(on) => void onSend({ ...value, enabled: on }).catch(() => {})}
        />
        <CardTitle>
          <label htmlFor="reverb">{m.sound_reverb()}</label>
        </CardTitle>
        <span className="text-xs text-muted-foreground max-sm:hidden">{m.sound_reverb_hint()}</span>
        <Value>{`${draft.value} / 10`}</Value>
      </div>
      <Slider
        id="reverb"
        aria-label={m.sound_reverb()}
        min={1}
        max={10}
        step={1}
        disabled={disabled || !value.enabled}
        value={draft.value}
        onValueChange={draft.change}
        onValueCommit={draft.commit}
      />
      <div className="flex justify-between text-[11px] text-muted-foreground">
        <span>1</span>
        <span>{m.sound_reverb_depth()}</span>
        <span>10</span>
      </div>
    </Card>
  );
}

export function SoundPage() {
  const { data } = useSnapshot();
  const apply = useApply();
  const applyEq = useApplyEq();
  const [selected, setSelected] = useState(2);
  const connected = !!data?.live;
  const f = featuresOf(data);
  const model = modelOf(data);
  const eqOff = !connected || !f.eq;
  const dynamicsOff = !connected || !f.dynamics;
  const reverbOff = !connected || !f.reverb;
  const tone = toneOf(data);
  const profiles = data?.settings.profiles ?? [];
  const source = tone.source;
  const presets = f.reverb ? PD200W_PRESET_LIST : PRESET_LIST;
  const presetLocked = f.reverb && !!source && PD200W_PRESET_LIST.some((p) => p.id === source);
  const editOff = eqOff || presetLocked;
  const sourceName = source ? (profiles.find((p) => p.id === source)?.name ?? presetName(source)) : m.sound_custom();
  // The band being changed; `null` shows what the microphone has.
  const edit = useDraft<{ index: number; band: EqBand } | null>(
    null,
    async (value) => value && apply.mutateAsync({ kind: "eqBand", value }),
    { keyOf: (value) => value?.index },
  );
  const eq = tone.eq.map((band, i) => (i === edit.value?.index ? edit.value.band : band));

  return (
    <main className="flex h-full flex-col gap-3 overflow-auto p-4 sm:px-6">
      {connected && !(f.eq || f.dynamics || f.reverb) && (
        <p
          role="note"
          className="rounded-2xl border border-dashed p-4 text-[13px] leading-relaxed text-muted-foreground"
        >
          {m.unsupported_page({ model })}
        </p>
      )}
      <section className="flex flex-col gap-2.5" aria-labelledby="profiles-title">
        <div className="flex flex-wrap items-center gap-3">
          <h2 id="profiles-title" className="text-base font-semibold">
            {m.sound_profiles()}
          </h2>
          <span className="text-xs text-muted-foreground">{m.sound_profiles_hint()}</span>
          <div className="ml-auto flex gap-2">
            <ImportButton />
            <ProfileDialog
              trigger={
                <Button variant="outline" size="sm" disabled={eqOff}>
                  <Plus aria-hidden />
                  {m.sound_profile_new()}
                </Button>
              }
            />
          </div>
        </div>
        <div className="grid grid-cols-[repeat(auto-fill,minmax(110px,1fr))] gap-2.5">
          {presets.map((p) => (
            <Tile
              key={p.id}
              name={presetName(p.id)}
              bands={p.eq}
              active={source === p.id}
              disabled={eqOff}
              onPick={() => applyEq.mutate(p.id)}
            />
          ))}
          {profiles.map((p, i) => (
            <ProfileTile key={p.id} profile={p} index={i} active={source === p.id} disabled={eqOff} />
          ))}
        </div>
      </section>

      <Card>
        <div className="flex flex-wrap items-center gap-3">
          <CardTitle>{m.sound_eq()}</CardTitle>
          <span className="text-xs text-muted-foreground max-md:hidden">
            {presetLocked ? m.sound_preset_readonly() : m.sound_eq_hint()}
          </span>
          <span className={cn("ml-auto text-xs", source ? "text-muted-foreground" : "text-warning")}>{sourceName}</span>
          <Button
            variant="ghost"
            size="sm"
            disabled={editOff}
            onClick={() => applyEq.mutate(source ?? (f.reverb ? "pd200w_original" : "flat"))}
            title={m.sound_eq_reset()}
          >
            <RotateCcw aria-hidden />
            {m.sound_eq_reset()}
          </Button>
        </div>
        <EqGraph
          bands={eq}
          selected={selected}
          disabled={editOff}
          onSelect={setSelected}
          onDrag={(index, band) => edit.change({ index, band })}
          onChange={(index, band) => edit.commit({ index, band })}
        />
        <div className="flex flex-wrap gap-1.5" role="tablist" aria-label={m.sound_bands()}>
          {eq.map((band, i) => (
            <button
              key={bandLabel(i)}
              type="button"
              role="tab"
              aria-selected={i === selected}
              onClick={() => setSelected(i)}
              className={cn(
                "rounded-lg border px-2.5 py-1 text-xs",
                i === selected ? "border-accent bg-accent-soft" : "bg-card",
                !band.enabled && "text-muted-foreground",
              )}
            >
              <span className="font-semibold">{bandLabel(i)}</span>
              <span className="text-muted-foreground"> · </span>
              <span className="font-mono">{formatHz(band.frequency)}</span>
            </button>
          ))}
        </div>
        <BandEditor
          index={selected}
          band={eq[selected]}
          disabled={editOff}
          onChange={(band) => edit.commit({ index: selected, band })}
        />
      </Card>

      {f.reverb && (
        <ReverbCard
          value={tone.reverb ?? { enabled: false, level: 1 }}
          disabled={reverbOff || presetLocked}
          onSend={(r) => apply.mutateAsync({ kind: "reverb", value: r })}
        />
      )}

      {(f.dynamics || !f.reverb) && (
        <div className="grid gap-3 md:grid-cols-2">
          <DynamicsCard
            id="compressor"
            title={m.sound_compressor()}
            hint={m.sound_compressor_hint()}
            scale={m.sound_threshold()}
            value={tone.compressor}
            min={-40}
            disabled={dynamicsOff}
            onSend={(d) => apply.mutateAsync({ kind: "compressor", value: d })}
          />
          <DynamicsCard
            id="limiter"
            title={m.sound_limiter()}
            hint={m.sound_limiter_hint()}
            scale={m.sound_ceiling()}
            value={tone.limiter}
            min={-80}
            disabled={dynamicsOff}
            onSend={(d) => apply.mutateAsync({ kind: "limiter", value: d })}
          />
        </div>
      )}
    </main>
  );
}
