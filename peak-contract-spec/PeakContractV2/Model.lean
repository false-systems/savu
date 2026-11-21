import Std

-- These optional constructor helpers are unused by the proofs and introduce
-- propositional extensionality. Keep the namespace audit dependency-free.
set_option genInjectivity false

namespace PeakContractV2

/-- Integer-factor fragment. A counterexample here also refutes a claim
quantified over arbitrary nonnegative rational factors. -/
structure Policy where
  limit : Nat
  margin : Nat
  deriving DecidableEq, Repr

structure State (n : Nat) where
  seen : Fin n → Bool
  live : Fin n → Bool
  peak : Fin n → Nat
  held : Fin n → Nat
  factor : Fin n → Nat
  slack : Fin n → Nat
  background : Nat

def initial (n : Nat) : State n :=
  ⟨fun _ => false, fun _ => false, fun _ => 0, fun _ => 0,
    fun _ => 1, fun _ => 0, 0⟩

def replace {n : Nat} {α : Type} (f : Fin n → α) (c : Fin n) (v : α) :=
  fun i => if i = c then v else f i

def total {n : Nat} (f : Fin n → Nat) : Nat := (List.ofFn f).sum

def consumerCharge {n : Nat} (s : State n) (c : Fin n) : Nat :=
  if s.live c then s.factor c * s.peak c + s.slack c else 0

def ledger {n : Nat} (s : State n) : Nat := total (consumerCharge s)
def trueCharge {n : Nat} (s : State n) : Nat := total s.held + s.background
def Authorized {n : Nat} (p : Policy) (s : State n) : Prop :=
  ledger s + p.margin ≤ p.limit

def Envelope {n : Nat} (p : Policy) (s : State n) : Prop :=
  (∀ c, if s.live c then s.held c ≤ s.factor c * s.peak c + s.slack c
    else s.held c = 0) ∧ s.background ≤ p.margin

instance {n : Nat} (p : Policy) (s : State n) : Decidable (Authorized p s) :=
  inferInstanceAs (Decidable (ledger s + p.margin ≤ p.limit))

instance {n : Nat} (p : Policy) (s : State n) : Decidable (Envelope p s) :=
  inferInstanceAs (Decidable ((∀ c, if s.live c then
    s.held c ≤ s.factor c * s.peak c + s.slack c else s.held c = 0) ∧
    s.background ≤ p.margin))

def register {n : Nat} (s : State n) (c : Fin n) (k slack : Nat) : State n :=
  { s with
    seen := replace s.seen c true
    live := replace s.live c true
    factor := replace s.factor c k
    slack := replace s.slack c slack }

def grant {n : Nat} (s : State n) (c : Fin n) (g : Nat) : State n :=
  { s with peak := replace s.peak c (s.peak c + g) }

def environment {n : Nat} (s : State n) (c : Fin n) (h : Nat) : State n :=
  { s with held := replace s.held c h }

def retire {n : Nat} (s : State n) (c : Fin n) : State n :=
  { s with live := replace s.live c false }

/-- The literal whole-transfer branch, without an unstated re-pricing rule.
Move holdings and peak-credit bytes together, then retire the empty sender
atomically. Historical peaks and registered factors/slacks are not reset. -/
def transfer {n : Nat} (s : State n) (src dst : Fin n) : State n :=
  { s with
    live := replace s.live src false
    held := replace (replace s.held src 0) dst (s.held dst + s.held src)
    peak := replace s.peak dst (s.peak dst + s.peak src) }

def CanTransfer {n : Nat} (s : State n) (src dst : Fin n) : Prop :=
  src ≠ dst ∧ s.live src = true ∧ s.live dst = true

instance {n : Nat} (s : State n) (src dst : Fin n) :
    Decidable (CanTransfer s src dst) :=
  inferInstanceAs (Decidable (src ≠ dst ∧ s.live src = true ∧ s.live dst = true))

/-- Each constructor is one atomic transition. No ordinary commitment release. -/
inductive Step {n : Nat} (p : Policy) : State n → State n → Prop where
  | register (s : State n) (c : Fin n) (k slack : Nat)
      (fresh : s.seen c = false)
      (empty : s.live c = false ∧ s.peak c = 0 ∧ s.held c = 0)
      (positive : 1 ≤ k) (fits : Authorized p (register s c k slack)) :
      Step p s (register s c k slack)
  | grant (s : State n) (c : Fin n) (g : Nat)
      (live : s.live c = true) (fits : Authorized p (grant s c g)) :
      Step p s (grant s c g)
  | refuse (s : State n) (c : Fin n) (g : Nat)
      (live : s.live c = true) (full : ¬ Authorized p (grant s c g)) :
      Step p s s
  | environment (s : State n) (c : Fin n) (h : Nat) (live : s.live c = true) :
      Step p s (environment s c h)
  | background (s : State n) (b : Nat) : Step p s { s with background := b }
  | retire (s : State n) (c : Fin n)
      (live : s.live c = true) (empty : s.held c = 0) :
      Step p s (retire s c)
  | transfer (s : State n) (src dst : Fin n) (ready : CanTransfer s src dst) :
      Step p s (transfer s src dst)

inductive Reachable {n : Nat} (p : Policy) : State n → Prop where
  | initial (fits : p.margin ≤ p.limit) : Reachable p (initial n)
  | next {s t : State n} (before : Reachable p s) (step : Step p s t) :
      Reachable p t

def AuthorizationClaim : Prop :=
  ∀ {n : Nat} (p : Policy) (s : State n), Reachable p s → Authorized p s

def SafetyClaim : Prop :=
  ∀ {n : Nat} (p : Policy) (s : State n),
    Reachable p s → Envelope p s → trueCharge s ≤ p.limit

def TransferEnvelopeClaim : Prop :=
  ∀ {n : Nat} (p : Policy) (s : State n) (src dst : Fin n),
    CanTransfer s src dst → Envelope p s → Envelope p (transfer s src dst)

end PeakContractV2
