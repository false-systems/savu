import ReCoverContract.Model

namespace ReCoverContract

theorem charge_update {n} (p : Policy n) (s : State n) (i : Fin n) (a : Account) :
    charge p (update s i a) =
      replace (charge p s) i (if a.live then rounded (p.terms i) a.peak else 0) := by
  funext j
  by_cases h : j = i
  · subst j; simp [charge, update, replace]
  · simp [charge, update, replace, h]

theorem retirementReturnsExactly {n} (p : Policy n) (s : State n) (i : Fin n)
    (live : (s.accounts i).live = true) (_empty : (s.accounts i).held = 0) :
    ledger p (retire s i) + rounded (p.terms i) (s.accounts i).peak = ledger p s := by
  have h := total_replace (charge p s) i 0
  simpa [ledger, retire, charge_update, charge, live] using h

theorem environmentLedger {n} (p : Policy n) (s : State n) (i : Fin n) (h : Nat) :
    ledger p (holdings s i h) = ledger p s := by
  unfold ledger
  apply congrArg total
  funext j
  by_cases eq : j = i
  · subst j; simp [holdings, update, replace, charge]
  · simp [holdings, update, replace, charge, eq]

theorem initialAuthorized {n} (p : Policy n) (fits : p.margin ≤ p.limit) :
    Authorized p (initial n) := by
  have zero : charge p (initial n) = (fun _ => 0) := by funext i; rfl
  rw [Authorized, ledger, zero]
  simpa [total_zero] using fits

theorem stepAuthorized {n} {p : Policy n} {s t : State n}
    (before : Authorized p s) (step : Step p s t) : Authorized p t := by
  cases step with
  | register _ _ _ fits => exact fits
  | grant _ _ _ fits => exact fits
  | refuse => exact before
  | retain => exact before
  | retire i live empty =>
    have balance := retirementReturnsExactly p s i live empty
    unfold Authorized at *
    omega
  | recover giver receiver x _ =>
    unfold recover
    dsimp only
    split
    · assumption
    · exact before
  | holdings i h _ =>
    simpa [Authorized, environmentLedger] using before
  | background => exact before

theorem authorization {n} {p : Policy n} {s : State n}
    (reachable : Reachable p s) : Authorized p s := by
  induction reachable with
  | start fits => exact initialAuthorized p fits
  | next _ step ih => exact stepAuthorized ih step

theorem envelope_update {n} {p : Policy n} {s : State n} {i : Fin n} {a : Account}
    (before : Envelope p s)
    (inside : if a.live then a.held ≤ capacity (p.terms i) a.peak else a.held = 0) :
    Envelope p (update s i a) := by
  constructor
  · intro j
    by_cases eq : j = i
    · subst j; simpa [update, replace] using inside
    · simpa [update, replace, eq] using before.1 j
  · exact before.2

theorem candidateEnvelope {n} {p : Policy n} {s : State n} {giver receiver : Fin n} {x : Nat}
    (before : Envelope p s) (ready : CanRecover s giver receiver x) :
    Envelope p (candidate p s giver receiver x) := by
  obtain ⟨_, liveA, liveB, _⟩ := ready
  unfold candidate
  apply envelope_update
  · apply envelope_update before
    have h := before.1 giver
    simp only [liveA, ite_true] at h
    by_cases empty : (s.accounts giver).held - x = 0
    · simp [empty]
    · simpa [empty, liveA] using
        Nat.le_trans (Nat.sub_le (s.accounts giver).held x) h
  · simpa [liveB] using targetCovers (p.terms receiver)
      (s.accounts receiver).peak ((s.accounts receiver).held + x)

theorem recoverEnvelope {n} {p : Policy n} {s : State n} {giver receiver : Fin n} {x : Nat}
    (before : Envelope p s) (ready : CanRecover s giver receiver x) :
    Envelope p (recover p s giver receiver x) := by
  unfold recover
  dsimp only
  split
  · exact candidateEnvelope before ready
  · exact before

theorem retainEnvelope {n} {p : Policy n} {s : State n} (before : Envelope p s) :
    Envelope p (retain s) := before

theorem grantEnvelope {n} {p : Policy n} {s : State n} {i : Fin n} {g : Nat}
    (before : Envelope p s) (live : (s.accounts i).live = true) :
    Envelope p (grant s i g) := by
  apply envelope_update before
  have h := before.1 i
  simp only [live, ite_true] at h
  simpa [live] using Nat.le_trans h
    (capacity_mono (p.terms i) (Nat.le_add_right (s.accounts i).peak g))

theorem retireEnvelope {n} {p : Policy n} {s : State n} {i : Fin n}
    (before : Envelope p s) (empty : (s.accounts i).held = 0) :
    Envelope p (retire s i) := by
  apply envelope_update before
  simpa using empty

theorem registerEnvelope {n} {p : Policy n} {s : State n} {i : Fin n}
    (before : Envelope p s) : Envelope p (register s i) := by
  apply envelope_update before
  simp

theorem held_le_charge {n} {p : Policy n} {s : State n}
    (envelope : Envelope p s) (i : Fin n) :
    (s.accounts i).held ≤ charge p s i := by
  have h := envelope.1 i
  cases live : (s.accounts i).live with
  | false => simpa [charge, live] using h
  | true =>
    simp only [live, ite_true] at h
    simpa [charge, live] using Nat.le_trans h
      (capacity_le_rounded (p.terms i) (s.accounts i).peak)

theorem envelopeCharge {n} {p : Policy n} {s : State n} (envelope : Envelope p s) :
    trueCharge s ≤ ledger p s + p.margin := by
  have h := total_mono _ _ (held_le_charge envelope)
  have b := envelope.2
  unfold trueCharge ledger
  omega

theorem conditionalSafety {n} {p : Policy n} {s : State n}
    (reachable : Reachable p s) (envelope : Envelope p s) :
    trueCharge s ≤ p.limit :=
  Nat.le_trans (envelopeCharge envelope) (authorization reachable)

def extra {n} (p : Policy n) (s : State n) : Nat :=
  total (fun i => charge p s i - livePeak s i)

theorem peak_le_charge {n} (p : Policy n) (s : State n) (i : Fin n) :
    livePeak s i ≤ charge p s i := by
  cases live : (s.accounts i).live with
  | false => simp [livePeak, charge, live]
  | true =>
    simpa [livePeak, charge, live] using Nat.le_trans
      (peak_le_capacity (p.terms i) (s.accounts i).peak)
      (capacity_le_rounded (p.terms i) (s.accounts i).peak)

theorem chargeDecomposition {n} (p : Policy n) (s : State n) :
    ledger p s = peaks s + extra p s := by
  rw [peaks, extra, ← total_add]
  unfold ledger
  congr 1
  funext i
  have h := peak_le_charge p s i
  omega

theorem sameStateDetection {n} {p : Policy n} {s : State n} {O : Nat}
    (envelope : Envelope p s) (reading : O = trueCharge s) :
    O - peaks s ≤ extra p s + p.margin := by
  have h := envelopeCharge envelope
  rw [chargeDecomposition] at h
  omega

theorem receiverMinimalRise {n} (p : Policy n) (s : State n) (i : Fin n) (x q : Nat) :
    max (s.accounts i).peak (needed (p.terms i) ((s.accounts i).held + x)) ≤ q ↔
    (s.accounts i).peak ≤ q ∧
      (s.accounts i).held + x ≤ capacity (p.terms i) q :=
  targetLeast _ _ _ _

theorem heldUpdateBalance {n} (s : State n) (i : Fin n) (a : Account) :
    trueCharge (update s i a) + (s.accounts i).held = trueCharge s + a.held := by
  have form : (fun j => ((update s i a).accounts j).held) =
      replace (fun j => (s.accounts j).held) i a.held := by
    funext j
    by_cases eq : j = i <;> simp [update, replace, eq]
  have h := total_replace (fun j => (s.accounts j).held) i a.held
  unfold trueCharge
  rw [form]
  change total (replace (fun j => (s.accounts j).held) i a.held) +
      s.background + (s.accounts i).held =
    total (fun j => (s.accounts j).held) + s.background + a.held
  omega

theorem candidateConservesHoldings {n} (p : Policy n) (s : State n)
    (a b : Fin n) (x : Nat) (ready : CanRecover s a b x) :
    trueCharge (candidate p s a b x) = trueCharge s := by
  obtain ⟨different, _, _, within⟩ := ready
  let giverAfter : Account := { s.accounts a with
    held := (s.accounts a).held - x
    live := if (s.accounts a).held - x = 0 then false else (s.accounts a).live }
  let receiverAfter : Account := { s.accounts b with
    held := (s.accounts b).held + x
    peak := max (s.accounts b).peak (needed (p.terms b) ((s.accounts b).held + x)) }
  have first := heldUpdateBalance s a giverAfter
  have second := heldUpdateBalance (update s a giverAfter) b receiverAfter
  have unchanged : ((update s a giverAfter).accounts b).held = (s.accounts b).held := by
    simp [update, replace, Ne.symm different]
  rw [unchanged] at second
  change trueCharge (update (update s a giverAfter) b receiverAfter) = trueCharge s
  change trueCharge (update s a giverAfter) + (s.accounts a).held =
    trueCharge s + ((s.accounts a).held - x) at first
  change trueCharge (update (update s a giverAfter) b receiverAfter) +
    (s.accounts b).held = trueCharge (update s a giverAfter) + ((s.accounts b).held + x) at second
  omega

theorem candidatePeaksDoNotShrink {n} (p : Policy n) (s : State n)
    (a b i : Fin n) (x : Nat) :
    (s.accounts i).peak ≤ ((candidate p s a b x).accounts i).peak := by
  by_cases receiver : i = b
  · subst i
    simpa [candidate, update, replace] using
      Nat.le_max_left (s.accounts b).peak (needed (p.terms b) ((s.accounts b).held + x))
  · by_cases giver : i = a
    · subst i; simp [candidate, update, replace, receiver]
    · simp [candidate, update, replace, receiver, giver]

end ReCoverContract
