import Std

namespace CooperativeContract

structure Policy where
  L : Nat
  M : Nat
  B : Nat
  deriving Repr, DecidableEq

abbrev ConsumerId (n : Nat) := Fin n

structure State (n : Nat) where
  registered : ConsumerId n → Bool
  committed : ConsumerId n → Nat
  held : ConsumerId n → Nat
  step : ConsumerId n → Nat
  background : Nat

def initial (n : Nat) : State n :=
  ⟨fun _ => false, fun _ => 0, fun _ => 0, fun _ => 0, 0⟩

def total {n : Nat} (f : ConsumerId n → Nat) : Nat :=
  (List.ofFn f).sum

def committedTotal {n : Nat} (s : State n) : Nat := total s.committed
def trueCharge {n : Nat} (s : State n) : Nat := total s.held + s.background
def liveSteps {n : Nat} (s : State n) : Nat :=
  total (fun c => if s.registered c then s.step c else 0)

def class1 (step : Nat) : Prop := step = 0
def class2 (step : Nat) : Prop := 0 < step

structure Envelope {n : Nat} (p : Policy) (s : State n) : Prop where
  perConsumer : ∀ c, s.registered c = true →
    s.held c ≤ s.committed c + s.step c
  stepsBounded : liveSteps s ≤ p.B
  backgroundBounded : s.background ≤ p.M
  registeredOnly : ∀ c, s.registered c = false →
    s.committed c = 0 ∧ s.held c = 0 ∧ s.step c = 0

def Authorized {n : Nat} (p : Policy) (s : State n) : Prop :=
  committedTotal s + p.B + p.M ≤ p.L

def grantFits {n : Nat} (p : Policy) (s : State n) (g : Nat) : Prop :=
  committedTotal s + g + p.B + p.M ≤ p.L

def replace {n : Nat} {α : Type} (f : ConsumerId n → α)
    (c : ConsumerId n) (value : α) : ConsumerId n → α :=
  fun i => if i = c then value else f i

/-- Each constructor is one atomic action. Environmental actions are not
silently constrained to preserve the envelope. -/
inductive Transition {n : Nat} (p : Policy) : State n → State n → Prop where
  | register (s : State n) (c : ConsumerId n) (step : Nat)
      (inactive : s.registered c = false)
      (empty : s.committed c = 0 ∧ s.held c = 0 ∧ s.step c = 0) :
      Transition p s { s with
        registered := replace s.registered c true
        step := replace s.step c step }
  | retire (s : State n) (c : ConsumerId n)
      (live : s.registered c = true)
      (empty : s.committed c = 0 ∧ s.held c = 0) :
      Transition p s { s with
        registered := replace s.registered c false
        step := replace s.step c 0 }
  | requestGranted (s : State n) (c : ConsumerId n) (g : Nat)
      (live : s.registered c = true) (fits : grantFits p s g) :
      Transition p s { s with committed := replace s.committed c (s.committed c + g) }
  | requestRefused (s : State n) (c : ConsumerId n) (g : Nat)
      (live : s.registered c = true) (doesNotFit : ¬ grantFits p s g) :
      Transition p s s
  | release (s : State n) (c : ConsumerId n) (r : Nat)
      (live : s.registered c = true) (withinCommitment : r ≤ s.committed c) :
      Transition p s { s with committed := replace s.committed c (s.committed c - r) }
  | grow (s : State n) (c : ConsumerId n) (g : Nat)
      (live : s.registered c = true) :
      Transition p s { s with held := replace s.held c (s.held c + g) }
  | shrink (s : State n) (c : ConsumerId n) (r : Nat)
      (live : s.registered c = true) (withinHoldings : r ≤ s.held c) :
      Transition p s { s with held := replace s.held c (s.held c - r) }
  | backgroundChange (s : State n) (background : Nat) :
      Transition p s { s with background := background }

/-- Chronological finite histories include the empty system before any action. -/
inductive Trace {n : Nat} (p : Policy) : List (State n) → Prop where
  | start : Trace p [initial n]
  | next {past : List (State n)} {s t : State n}
      (history : Trace p (past ++ [s])) (action : Transition p s t) :
      Trace p (past ++ [s, t])

def Reachable {n : Nat} (p : Policy) (s : State n) : Prop :=
  ∃ past, Trace p (past ++ [s])

def ReadAt {n : Nat} (s : State n) (O : Nat) : Prop := O = trueCharge s

/-- A reading refers to a state already in this history. It does not mutate it. -/
def Reading {n : Nat} (p : Policy) (history : List (State n)) (O : Nat) : Prop :=
  Trace p history ∧ ∃ source ∈ history, ReadAt source O

def AuthorizationClaim : Prop :=
  ∀ {n : Nat} (p : Policy) (s : State n), Reachable p s → Authorized p s

def SafetyClaim : Prop :=
  ∀ {n : Nat} (p : Policy) (s : State n),
    Reachable p s → Envelope p s → trueCharge s ≤ p.L

def DetectionClaim : Prop :=
  ∀ {n : Nat} (p : Policy) (s : State n) (O : Nat),
    Envelope p s → ReadAt s O → O - committedTotal s ≤ p.B + p.M

end CooperativeContract
