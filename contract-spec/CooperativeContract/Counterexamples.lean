import CooperativeContract.Initialized

namespace CooperativeContract

/-- A commitment-only release preserves the envelope exactly when the remaining
commitment plus the step still covers the releasing consumer's holdings. -/
theorem releaseEnvelopeIff {n : Nat} {p : Policy} {s : State n}
    (envelope : Envelope p s) (c : Fin n) (live : s.registered c = true)
    (r : Nat) :
    Envelope p { s with committed := replace s.committed c (s.committed c - r) } ↔
      s.held c ≤ s.committed c - r + s.step c := by
  constructor
  · intro after
    simpa [replace] using after.perConsumer c live
  · intro remaining
    constructor
    · intro i hi
      by_cases same : i = c
      · subst i
        simpa [replace] using remaining
      · simpa [replace, same] using envelope.perConsumer i hi
    · exact envelope.stepsBounded
    · exact envelope.backgroundBounded
    · intro i inactive
      have different : i ≠ c := by
        intro same
        subst i
        simp [live] at inactive
      simpa [replace, different] using envelope.registeredOnly i inactive

namespace Examples

def unitPolicy : Policy := ⟨1, 0, 0⟩
def one (committed held : Nat) : State 1 :=
  ⟨fun _ => true, fun _ => committed, fun _ => held, fun _ => 0, 0⟩

@[simp] theorem replace_one {α : Type} (f : Fin 1 → α) (v : α) :
    CooperativeContract.replace f 0 v = fun _ => v := by
  funext i
  have hi : i = 0 := by apply Fin.ext; omega
  subst i
  rfl

theorem unitValid : ValidInitialization unitPolicy := by change 0 + 0 ≤ 1; decide

theorem registerOne : Transition unitPolicy (initial 1) (one 0 0) := by
  simpa [initial, one] using
    (Transition.register (p := unitPolicy) (initial 1) 0 0 rfl (by decide))

theorem grantOne : Transition unitPolicy (one 0 0) (one 1 0) := by
  simpa [one] using
    (Transition.requestGranted (p := unitPolicy) (one 0 0) 0 1 rfl (by change 0+1+0+0≤1; decide))

theorem growOne : Transition unitPolicy (one 1 0) (one 1 1) := by
  simpa [one] using (Transition.grow (p := unitPolicy) (one 1 0) 0 1 rfl)

def occupiedHistory : List (State 1) := [initial 1, one 0 0, one 1 0, one 1 1]

theorem occupiedTrace : Trace unitPolicy occupiedHistory := by
  have a : Trace unitPolicy [initial 1, one 0 0] :=
    Trace.next (past := []) Trace.start registerOne
  have b : Trace unitPolicy [initial 1, one 0 0, one 1 0] :=
    Trace.next (past := [initial 1]) a grantOne
  exact Trace.next (past := [initial 1, one 0 0]) b growOne

def staleHistory : List (State 1) := occupiedHistory ++ [one 1 0, one 0 0]

theorem staleTrace : Trace unitPolicy staleHistory := by
  have shrink : Transition unitPolicy (one 1 1) (one 1 0) := by
    simpa [one] using
      (Transition.shrink (p := unitPolicy) (one 1 1) 0 1 rfl (by decide))
  have release : Transition unitPolicy (one 1 0) (one 0 0) := by
    simpa [one] using
      (Transition.release (p := unitPolicy) (one 1 0) 0 1 rfl (by decide))
  have a := Trace.next (past := [initial 1, one 0 0, one 1 0]) occupiedTrace shrink
  exact Trace.next (past := [initial 1, one 0 0, one 1 0, one 1 1]) a release

theorem staleEnvelope : ∀ s ∈ staleHistory, Envelope unitPolicy s := by
  intro s member
  simp only [staleHistory, occupiedHistory, List.mem_append, List.mem_cons,
    List.not_mem_nil, or_false] at member
  rcases member with (rfl | rfl | rfl | rfl) | rfl | rfl <;>
    constructor <;> decide

theorem staleComparison : Reading unitPolicy staleHistory 1 ∧
    1 - committedTotal (one 0 0) > unitPolicy.B + unitPolicy.M := by
  constructor
  · exact ⟨staleTrace, one 1 1, by simp [staleHistory, occupiedHistory], rfl⟩
  · decide

/-- Explicitly broken atomicity: both checks read the old state, followed by
one combined recording. This is not a Transition constructor. -/
inductive SplitDecision {n : Nat} (p : Policy) : State n → State n → Prop where
  | twoGrants (s : State n) (a b : Fin n) (g h : Nat)
      (distinct : a ≠ b) (liveA : s.registered a = true) (liveB : s.registered b = true)
      (checkA : grantFits p s g) (checkB : grantFits p s h) :
      SplitDecision p s { s with committed := (CooperativeContract.replace
        (CooperativeContract.replace s.committed a (s.committed a + g)) b (s.committed b + h)) }

def firstRegistered : State 2 := { initial 2 with
  registered := CooperativeContract.replace (initial 2).registered 0 true
  step := CooperativeContract.replace (initial 2).step 0 0 }
def twoEmpty : State 2 := { firstRegistered with
  registered := CooperativeContract.replace firstRegistered.registered 1 true
  step := CooperativeContract.replace firstRegistered.step 1 0 }
def twoGranted : State 2 := { twoEmpty with committed := (CooperativeContract.replace
  (CooperativeContract.replace twoEmpty.committed 0 1) 1 1) }

theorem twoRegistrationTrace :
    Trace unitPolicy [initial 2, firstRegistered, twoEmpty] := by
  have first : Transition unitPolicy (initial 2) firstRegistered := by
    exact Transition.register (p := unitPolicy) (initial 2) 0 0 rfl (by decide)
  have second : Transition unitPolicy firstRegistered twoEmpty := by
    exact Transition.register (p := unitPolicy) firstRegistered 1 0 (by decide) (by decide)
  exact Trace.next (past := [initial 2])
    (Trace.next (past := []) Trace.start first) second

theorem nonAtomicGrants : SplitDecision unitPolicy twoEmpty twoGranted ∧
    ¬ Authorized unitPolicy twoGranted := by
  constructor
  · exact SplitDecision.twoGrants twoEmpty 0 1 1 1 (by decide) rfl rfl
      (by change 0+1+0+0≤1; decide) (by change 0+1+0+0≤1; decide)
  · change ¬ ((2 : Nat) + 0 + 0 ≤ 1)
    decide

theorem nonAtomicTrace : Trace unitPolicy [initial 2, firstRegistered, twoEmpty] ∧
    Envelope unitPolicy twoEmpty ∧ SplitDecision unitPolicy twoEmpty twoGranted ∧
    ¬ Authorized unitPolicy twoGranted := by
  refine ⟨twoRegistrationTrace, ?_, nonAtomicGrants⟩
  constructor <;> decide

/-- A reading-triggered retirement wrongly changes commitment, not holdings. -/
inductive RetireOnRise {n : Nat} : State n → Nat → Nat → State n → Prop where
  | record (s : State n) (c : Fin n) (oldO newO : Nat) (live : s.registered c = true)
      (rose : oldO < newO) (reading : ReadAt s newO) :
      RetireOnRise s oldO newO { s with committed := replace s.committed c 0 }

theorem retireOnRiseTrace :
    Trace unitPolicy occupiedHistory ∧ ReadAt (one 1 0) 0 ∧
    RetireOnRise (one 1 1) 0 1 (one 0 1) ∧
    Transition unitPolicy (one 0 1) (one 1 1) ∧
    Transition unitPolicy (one 1 1) (one 1 2) ∧
    Authorized unitPolicy (one 1 2) ∧ trueCharge (one 1 2) > unitPolicy.L := by
  refine ⟨occupiedTrace, rfl, ?_, ?_, ?_, ?_, ?_⟩
  · simpa [one] using RetireOnRise.record (one 1 1) 0 0 1 rfl (by decide) rfl
  · simpa [one] using
      (Transition.requestGranted (p := unitPolicy) (one 0 1) 0 1 rfl (by change 0+1+0+0≤1; decide))
  · simpa [one] using (Transition.grow (p := unitPolicy) (one 1 1) 0 1 rfl)
  · change 1 + 0 + 0 ≤ 1; decide
  · change 2 > 1; decide

/-- Separate class-3 state: the extra consumer has no finite step field. -/
structure WithUnbounded (n : Nat) where
  bounded : State n
  registered : Bool
  unboundedHeld : Nat

def extendedCharge {n : Nat} (s : WithUnbounded n) : Nat :=
  trueCharge s.bounded + s.unboundedHeld

inductive UnboundedMove {n : Nat} : WithUnbounded n → WithUnbounded n → Prop where
  | register (s : State n) : UnboundedMove ⟨s, false, 0⟩ ⟨s, true, 0⟩
  | grow (s : State n) (h g : Nat) : UnboundedMove ⟨s, true, h⟩ ⟨s, true, h + g⟩

theorem class3Trace :
    UnboundedMove ⟨initial 0, false, 0⟩ ⟨initial 0, true, 0⟩ ∧
    UnboundedMove ⟨initial 0, true, 0⟩ ⟨initial 0, true, 2⟩ ∧
    Authorized unitPolicy (initial 0) ∧
    extendedCharge ⟨initial 0, true, 2⟩ > unitPolicy.L := by
  exact ⟨UnboundedMove.register _, UnboundedMove.grow _ 0 2,
    initialAuthorized unitValid, by decide⟩

def earlyReleaseHistory : List (State 1) := occupiedHistory ++ [one 0 1]

theorem earlyReleaseTrace : Trace unitPolicy earlyReleaseHistory ∧
    ¬ Envelope unitPolicy (one 0 1) ∧ Authorized unitPolicy (one 0 1) := by
  have action : Transition unitPolicy (one 1 1) (one 0 1) := by
    simpa [one] using
      (Transition.release (p := unitPolicy) (one 1 1) 0 1 rfl (by decide))
  refine ⟨Trace.next (past := [initial 1, one 0 0, one 1 0]) occupiedTrace action, ?_, ?_⟩
  · intro envelope
    have bound := envelope.perConsumer 0 rfl
    change 1 ≤ 0 + 0 at bound
    omega
  · change 0 + 0 + 0 ≤ 1; decide

/-- Non-vacuous witness: a positive step, a positive background margin and a
nonzero grant together reach the limit exactly while satisfying the envelope. -/
def boundedPolicy : Policy := ⟨5, 1, 1⟩

def bounded (committed held background : Nat) : State 1 :=
  ⟨fun _ => true, fun _ => committed, fun _ => held, fun _ => 1, background⟩

theorem boundedWitness : ValidInitialization boundedPolicy ∧
    Reachable boundedPolicy (bounded 3 4 1) ∧ Envelope boundedPolicy (bounded 3 4 1) ∧
    class2 ((bounded 3 4 1).step 0) ∧ trueCharge (bounded 3 4 1) = boundedPolicy.L := by
  refine ⟨by change 1+1≤5; decide, ?_, ?_, by change 0<1; decide, rfl⟩
  · have register : Transition boundedPolicy (initial 1) (bounded 0 0 0) := by
      simpa [initial, bounded] using
        (Transition.register (p := boundedPolicy) (initial 1) 0 1 rfl (by decide))
    have grant : Transition boundedPolicy (bounded 0 0 0) (bounded 3 0 0) := by
      simpa [bounded] using (Transition.requestGranted (p := boundedPolicy)
        (bounded 0 0 0) 0 3 rfl (by change 0+3+1+1≤5; decide))
    have grow : Transition boundedPolicy (bounded 3 0 0) (bounded 3 4 0) := by
      simpa [bounded] using (Transition.grow (p := boundedPolicy) (bounded 3 0 0) 0 4 rfl)
    have a : Trace boundedPolicy [initial 1, bounded 0 0 0] :=
      Trace.next (past := []) Trace.start register
    have b : Trace boundedPolicy [initial 1, bounded 0 0 0, bounded 3 0 0] :=
      Trace.next (past := [initial 1]) a grant
    have c : Trace boundedPolicy [initial 1, bounded 0 0 0, bounded 3 0 0, bounded 3 4 0] :=
      Trace.next (past := [initial 1, bounded 0 0 0]) b grow
    exact ⟨[initial 1, bounded 0 0 0, bounded 3 0 0, bounded 3 4 0],
      Trace.next (past := [initial 1, bounded 0 0 0, bounded 3 0 0]) c
        (Transition.backgroundChange (bounded 3 4 0) 1)⟩
  · constructor <;> decide

end Examples
end CooperativeContract
