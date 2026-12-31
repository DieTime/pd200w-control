import { CircleAlert, Mic, MicOff } from "lucide-react";
import { useState } from "react";
import { CalibrateDialog } from "@/components/calibrate-dialog";
import { inTarget, LevelMeter, MeterScale } from "@/components/level-meter";
import { RecordingCard } from "@/components/recording-card";
import { Button } from "@/components/ui/button";
import { Card, CardTitle, Value } from "@/components/ui/card";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { Slider } from "@/components/ui/slider";
import { Switch } from "@/components/ui/switch";
import { UnsupportedNote } from "@/components/unsupported-note";
import { MAX_BOOST_DB, type MonitorMode } from "@/lib/bindings";
import { useDraft } from "@/lib/draft";
import { featuresOf, modelOf } from "@/lib/features";
import { dbToPercent, formatDb, formatNumber, percentToDb } from "@/lib/format";
import { useApply, useLevel, useSetBoost, useSetProtected, useSnapshot } from "@/lib/queries";
import { cn, num, useMediaQuery } from "@/lib/utils";
import { m } from "@/paraglide/messages";

function LevelPanel({ muted, canMute, onMute }: { muted: boolean; canMute: boolean; onMute: () => void }) {
  const level = useLevel();
  // A narrow window has the panel on top of the cards: a lying meter leaves room for them.
  const beside = useMediaQuery("(min-width: 1024px)");
  const peak = num(level.peakDb, -60);
  const numbers = (
    <div className="grid grid-cols-2 gap-2 max-lg:w-56">
      <div className="rounded-xl border bg-card p-2.5">
        <div className="text-[11px] text-muted-foreground">{m.basics_peak()}</div>
        <div
          className={cn(
            "font-mono text-lg tabular-nums",
            inTarget(peak) && "text-success",
            level.clipping && "text-danger",
          )}
        >
          {formatNumber(peak, 1)}
        </div>
      </div>
      <div className="rounded-xl border bg-card p-2.5">
        <div className="text-[11px] text-muted-foreground">{m.basics_current()}</div>
        <div className="font-mono text-lg tabular-nums">{formatNumber(num(level.currentDb, -60), 1)}</div>
      </div>
    </div>
  );
  const target = (
    <p className="text-[11px] text-muted-foreground">
      {m.basics_target()} <span className="font-medium whitespace-nowrap text-success">−12 … −6 dB</span>
    </p>
  );
  const mute = (
    <Button
      size="lg"
      variant={muted ? "destructive" : "outline"}
      aria-pressed={muted}
      disabled={!canMute}
      onClick={onMute}
      className={cn("whitespace-normal max-lg:h-auto max-lg:flex-1 lg:w-full", muted && "border border-danger/50")}
    >
      {muted ? <MicOff aria-hidden /> : <Mic aria-hidden />}
      {muted ? m.basics_muted() : m.basics_mute()}
    </Button>
  );
  return (
    <aside className="flex w-full shrink-0 flex-col gap-3 border-b p-4 sm:px-6 lg:w-64 lg:border-r lg:border-b-0 lg:px-4">
      <div className="flex flex-wrap items-baseline gap-x-3">
        <h2 className="text-xs font-semibold tracking-wider text-muted-foreground uppercase">{m.basics_level()}</h2>
        <span className="text-[11px] text-muted-foreground">{m.basics_level_hint()}</span>
        {!beside && <div className="ml-auto">{target}</div>}
      </div>
      {beside ? (
        <>
          <div className="flex min-h-48 flex-1 gap-2">
            <MeterScale />
            <LevelMeter level={level} className="w-11 rounded-lg border bg-card-inset p-1" />
            <div className="w-24 pt-[9%] pl-1 leading-relaxed">{target}</div>
          </div>
          {numbers}
          {mute}
        </>
      ) : (
        <>
          <div>
            <LevelMeter level={level} orientation="horizontal" count={60} className="mb-1.5 h-6" />
            <MeterScale orientation="horizontal" />
          </div>
          <div className="flex items-stretch gap-3">
            {numbers}
            {mute}
          </div>
        </>
      )}
    </aside>
  );
}

const MAX_PERCENT = dbToPercent(MAX_BOOST_DB);
/** 200 % is a little more than the maximum in dB, which the core refuses to exceed. */
const volumeDb = (percent: number) => Math.min(MAX_BOOST_DB, percentToDb(percent));

/** The Flatpak cannot restart pipewire-pulse itself (`pipewire::RESTART_COMMAND`). */
const RESTART_PULSE = "systemctl --user restart pipewire-pulse";

function BoostControl({
  boostDb,
  remembered,
  protectedFromApps,
  sandboxed,
}: {
  boostDb: number | null;
  remembered: number;
  protectedFromApps: boolean;
  sandboxed: boolean;
}) {
  const setBoost = useSetBoost();
  const setProtected = useSetProtected();
  // Switching restarts pipewire-pulse (the user does that in the Flatpak): ask first (null = no question open).
  const [confirm, setConfirm] = useState<boolean | null>(null);
  const available = boostDb !== null;
  const db = num(boostDb);
  const draft = useDraft(dbToPercent(db), (p) => setBoost.mutateAsync(volumeDb(p)), { ms: 120 });
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2.5">
        <Switch
          checked={db > 0}
          disabled={!available}
          aria-label={m.basics_boost_on()}
          onCheckedChange={(on) => setBoost.mutate(on ? remembered || 10 : 0)}
        />
        <label htmlFor="boost" className="font-medium">
          {m.basics_boost()}
        </label>
        <span className="text-xs text-muted-foreground max-sm:hidden">{m.basics_boost_hint()}</span>
        <span className="ml-auto text-xs text-muted-foreground">
          {draft.value > 0 && formatDb(volumeDb(draft.value), { signed: true })}
        </span>
        <Value className="ml-0">{draft.value} %</Value>
      </div>
      <Slider
        id="boost"
        aria-label={m.basics_boost()}
        min={0}
        max={MAX_PERCENT}
        step={5}
        disabled={!available}
        value={draft.value}
        onValueChange={draft.change}
        onValueCommit={draft.commit}
      />
      <div className="flex items-center justify-between gap-3 text-[11px] text-muted-foreground">
        <span>0 %</span>
        {available ? (
          <div className="flex items-center gap-2" title={m.basics_protect_hint()}>
            <Switch
              id="protect"
              className="scale-90"
              checked={protectedFromApps}
              disabled={setProtected.isPending}
              onCheckedChange={(on) => setConfirm(on)}
            />
            <label htmlFor="protect" className="text-xs font-medium text-foreground">
              {m.basics_protect()}
            </label>
            <span className="text-xs max-md:hidden">{m.basics_protect_short()}</span>
          </div>
        ) : (
          <span>{m.error_noAudioSource()}</span>
        )}
        <span>{MAX_PERCENT} %</span>
      </div>
      {db < 0 && (
        <div role="alert" className="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-xs text-warning">
          <span className="flex items-center gap-1.5">
            <CircleAlert className="size-3.5 shrink-0" aria-hidden />
            {m.basics_volume_low({ percent: dbToPercent(db) })}
          </span>
          <Button variant="outline" size="sm" onClick={() => setBoost.mutate(0)}>
            {m.basics_volume_reset()}
          </Button>
        </div>
      )}
      <Dialog open={confirm !== null} onOpenChange={(open) => !open && setConfirm(null)}>
        <DialogContent>
          <DialogTitle>{m.basics_protect()}</DialogTitle>
          {confirm && <DialogDescription>{m.protect_confirm_on()}</DialogDescription>}
          {sandboxed ? (
            <>
              <p className="leading-relaxed text-muted-foreground">{m.protect_confirm_restart_flatpak()}</p>
              <pre className="overflow-x-auto rounded-lg bg-card-inset p-3 font-mono text-xs">{RESTART_PULSE}</pre>
            </>
          ) : (
            <p className="leading-relaxed text-muted-foreground">{m.protect_confirm_restart()}</p>
          )}
          <div className="flex justify-end gap-2">
            <Button variant="outline" onClick={() => setConfirm(null)}>
              {m.common_cancel()}
            </Button>
            <Button
              onClick={() => {
                if (confirm !== null) setProtected.mutate(confirm);
                setConfirm(null);
              }}
            >
              {confirm ? m.protect_switch_on() : m.protect_switch_off()}
            </Button>
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}

function SliderRow({
  id,
  label,
  hint,
  value,
  max,
  disabled,
  suffix,
  onSend,
}: {
  id: string;
  label: string;
  hint?: string;
  value: number;
  max: number;
  disabled: boolean;
  suffix?: string;
  onSend: (v: number) => Promise<unknown>;
}) {
  const draft = useDraft(value, onSend);
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-baseline gap-2">
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
        <Value>
          {draft.value}
          {suffix}
        </Value>
      </div>
      <Slider
        id={id}
        aria-label={label}
        min={0}
        max={max}
        step={1}
        disabled={disabled}
        value={draft.value}
        onValueChange={draft.change}
        onValueCommit={draft.commit}
      />
    </div>
  );
}

function monitorModeOf(mic: boolean, computer: boolean): MonitorMode {
  if (mic && computer) return "both";
  if (mic) return "mic";
  if (computer) return "computer";
  return "off";
}

const NC_LEVELS: { value: number; label: () => string }[] = [
  { value: 0, label: m.basics_nc_slight },
  { value: 20, label: m.basics_nc_moderate },
  { value: 40, label: m.basics_nc_aggressive },
];

export function BasicsPage() {
  const { data } = useSnapshot();
  const apply = useApply();
  const live = data?.live;
  const connected = !!live;
  const gain = live?.gain ?? 0;
  const f = featuresOf(data);
  const model = modelOf(data);
  const scale20 = f.discreteNc;
  return (
    // The page scrolls as a whole, so the level column ends where the cards end.
    <div className="h-full overflow-auto">
      <div className="flex flex-col lg:flex-row">
        <LevelPanel
          muted={!!live?.mute}
          canMute={connected && f.mute}
          onMute={() => apply.mutate({ kind: "mute", value: !live?.mute })}
        />
        <main className="flex min-w-0 flex-1 flex-col gap-3 p-4 sm:px-6">
          <Card>
            <div className="flex items-center gap-3">
              <CardTitle>{m.basics_volume()}</CardTitle>
              <CalibrateDialog disabled={!connected || !f.gain} />
            </div>
            <div className="flex flex-col gap-1.5">
              <SliderRow
                id="gain"
                label={m.basics_gain()}
                hint={m.basics_gain_hint()}
                value={scale20 ? Math.round(gain / 5) : gain}
                max={scale20 ? 20 : 100}
                disabled={!connected || !f.gain}
                onSend={(v) => apply.mutateAsync({ kind: "gain", value: scale20 ? v * 5 : v })}
              />
              {connected && !f.gain && <UnsupportedNote model={model} />}
              <div
                className={cn(
                  "grid text-center text-[11px] text-muted-foreground",
                  scale20 ? "grid-cols-[7fr_11fr_3fr]" : "grid-cols-3",
                )}
              >
                <span>0–10 cm</span>
                <span>11–30 cm</span>
                <span>31–50 cm</span>
              </div>
              {connected && f.gain && gain >= 100 && (
                <p className="flex items-center gap-1.5 text-xs text-warning">
                  <CircleAlert className="size-3.5" aria-hidden />
                  {m.basics_gain_max()}
                </p>
              )}
            </div>
            <BoostControl
              boostDb={data?.boostDb ?? null}
              remembered={num(data?.settings.boostDb, 10)}
              protectedFromApps={!!data?.protected}
              sandboxed={!!data?.sandboxed}
            />
          </Card>

          <div className="grid gap-3 md:grid-cols-2">
            <Card>
              <CardTitle>{m.basics_headphones()}</CardTitle>
              {f.monitorModes ? (
                (() => {
                  const mode = live?.monitorMode ?? "both";
                  const hasMic = mode === "mic" || mode === "both";
                  const hasComputer = mode === "computer" || mode === "both";
                  const setMonitor = (mic: boolean, pc: boolean) =>
                    apply.mutate({ kind: "monitorMode", value: monitorModeOf(mic, pc) });
                  return (
                    <div className="flex flex-col gap-1.5">
                      <div className="flex items-baseline gap-2">
                        <span className="font-medium">{m.basics_monitor()}</span>
                        <span className="text-xs text-muted-foreground">{m.basics_monitor_hint()}</span>
                      </div>
                      <div className="flex flex-wrap gap-5 pt-0.5">
                        <label
                          className={cn(
                            "flex items-center gap-2 text-sm",
                            connected ? "cursor-pointer" : "cursor-not-allowed opacity-50",
                          )}
                        >
                          <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={hasMic}
                            disabled={!connected}
                            onChange={(e) => setMonitor(e.target.checked, hasComputer)}
                          />
                          <span>{m.basics_monitor_mode_mic()}</span>
                        </label>
                        <label
                          className={cn(
                            "flex items-center gap-2 text-sm",
                            connected ? "cursor-pointer" : "cursor-not-allowed opacity-50",
                          )}
                        >
                          <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={hasComputer}
                            disabled={!connected}
                            onChange={(e) => setMonitor(hasMic, e.target.checked)}
                          />
                          <span>{m.basics_monitor_mode_computer()}</span>
                        </label>
                      </div>
                    </div>
                  );
                })()
              ) : (
                <div className="flex items-center gap-2.5">
                  <Switch
                    id="monitor"
                    checked={!!live?.monitor}
                    disabled={!connected || !f.monitor}
                    onCheckedChange={(on) => apply.mutate({ kind: "monitor", value: on })}
                  />
                  <label htmlFor="monitor" className="font-medium">
                    {m.basics_monitor()}
                  </label>
                  <span className="text-xs text-muted-foreground">{m.basics_monitor_hint()}</span>
                </div>
              )}
              {connected && !f.monitor && <UnsupportedNote model={model} />}
              <SliderRow
                id="headphone"
                label={m.basics_headphone_volume()}
                value={scale20 ? Math.round((live?.headphone ?? 0) / 5) : (live?.headphone ?? 0)}
                max={scale20 ? 20 : 100}
                disabled={!connected || !f.headphone}
                onSend={(v) => apply.mutateAsync({ kind: "headphone", value: scale20 ? v * 5 : v })}
              />
            </Card>

            <Card>
              <CardTitle>{m.basics_noise()}</CardTitle>
              <div className="flex items-center gap-2.5">
                <Switch
                  id="nc"
                  checked={!!live?.noiseCancellation}
                  disabled={!connected || !f.noiseCancellation}
                  onCheckedChange={(on) => apply.mutate({ kind: "noiseCancellation", value: on })}
                />
                <label htmlFor="nc" className="font-medium">
                  {m.basics_nc()}
                </label>
              </div>
              {f.discreteNc ? (
                <div className="flex flex-col gap-1.5">
                  <span className="font-medium">{m.basics_nc_strength()}</span>
                  <div className="grid grid-cols-3 gap-1.5">
                    {NC_LEVELS.map((lvl) => {
                      const cur = live?.ncStrength ?? 0;
                      const active =
                        (lvl.value === 0 && cur <= 13) ||
                        (lvl.value === 20 && cur > 13 && cur <= 26) ||
                        (lvl.value === 40 && cur > 26);
                      return (
                        <Button
                          key={lvl.value}
                          type="button"
                          size="sm"
                          variant={active ? "default" : "outline"}
                          aria-pressed={active}
                          disabled={!connected || !live?.noiseCancellation}
                          onClick={() => apply.mutate({ kind: "ncStrength", value: lvl.value })}
                        >
                          {lvl.label()}
                        </Button>
                      );
                    })}
                  </div>
                </div>
              ) : (
                <SliderRow
                  id="nc-strength"
                  label={m.basics_nc_strength()}
                  value={live?.ncStrength ?? 0}
                  max={40}
                  suffix=" / 40"
                  disabled={!connected || !f.noiseCancellation || !live?.noiseCancellation}
                  onSend={(v) => apply.mutateAsync({ kind: "ncStrength", value: v })}
                />
              )}
              {connected && !f.noiseCancellation && <UnsupportedNote model={model} />}
            </Card>
          </div>

          <RecordingCard connected={connected} />
        </main>
      </div>
    </div>
  );
}
