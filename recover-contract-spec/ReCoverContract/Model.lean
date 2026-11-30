import ReCoverContract.Arithmetic

namespace ReCoverContract

structure Account where
  seen : Bool := false
  live : Bool := false
  peak : Nat := 0
  held : Nat := 0
  deriving DecidableEq

structure State (n : Nat) where
  accounts : Fin n → Account
  background : Nat := 0

structure Policy (n : Nat) where
  limit : Nat
  margin : Nat
  terms : Fin n → Terms

def initial (n : Nat) : State n := ⟨fun _ => {}, 0⟩
def charge {n : Nat} (p : Policy n) (s : State n) (i : Fin n) : Nat :=
  if (s.accounts i).live then rounded (p.terms i) (s.accounts i).peak else 0
def livePeak {n : Nat} (s : State n) (i : Fin n) : Nat :=
  if (s.accounts i).live then (s.accounts i).peak else 0
def ledger {n : Nat} (p : Policy n) (s : State n) := total (charge p s)
def peaks {n : Nat} (s : State n) := total (livePeak s)
def trueCharge {n : Nat} (s : State n) := total (fun i => (s.accounts i).held) + s.background
def Authorized {n : Nat} (p : Policy n) (s : State n) : Prop :=
  ledger p s + p.margin ≤ p.limit
def Envelope {n : Nat} (p : Policy n) (s : State n) : Prop :=
  (∀ i, if (s.accounts i).live then
    (s.accounts i).held ≤ capacity (p.terms i) (s.accounts i).peak
    else (s.accounts i).held = 0) ∧ s.background ≤ p.margin

instance {n} (p : Policy n) (s : State n) : Decidable (Authorized p s) :=
  inferInstanceAs (Decidable (ledger p s + p.margin ≤ p.limit))
instance {n} (p : Policy n) (s : State n) : Decidable (Envelope p s) :=
  inferInstanceAs (Decidable ((∀ i, if (s.accounts i).live then
    (s.accounts i).held ≤ capacity (p.terms i) (s.accounts i).peak
    else (s.accounts i).held = 0) ∧ s.background ≤ p.margin))

def update {n} (s : State n) (i : Fin n) (a : Account) : State n :=
  { s with accounts := replace s.accounts i a }
def register {n} (s : State n) (i : Fin n) : State n :=
  update s i { seen := true, live := true }
def grant {n} (s : State n) (i : Fin n) (g : Nat) : State n :=
  update s i { s.accounts i with peak := (s.accounts i).peak + g }
def retire {n} (s : State n) (i : Fin n) : State n :=
  update s i { s.accounts i with live := false }
def holdings {n} (s : State n) (i : Fin n) (h : Nat) : State n :=
  update s i { s.accounts i with held := h }
def retain {n} (s : State n) : State n := s

def CanRecover {n} (s : State n) (giver receiver : Fin n) (x : Nat) : Prop :=
  giver ≠ receiver ∧ (s.accounts giver).live = true ∧
  (s.accounts receiver).live = true ∧ x ≤ (s.accounts giver).held

def candidate {n} (p : Policy n) (s : State n) (giver receiver : Fin n) (x : Nat) : State n :=
  let a := s.accounts giver
  let b := s.accounts receiver
  let left := a.held - x
  update (update s giver { a with held := left, live := if left = 0 then false else a.live })
    receiver { b with
      held := b.held + x
      peak := max b.peak (needed (p.terms receiver) (b.held + x)) }

def recover {n} (p : Policy n) (s : State n) (giver receiver : Fin n) (x : Nat) : State n :=
  let proposed := candidate p s giver receiver x
  if Authorized p proposed then proposed else retain s

inductive Step {n} (p : Policy n) : State n → State n → Prop where
  | register (s) (i) (fresh : (s.accounts i).seen = false)
      (empty : s.accounts i = ({} : Account)) (fits : Authorized p (register s i)) :
      Step p s (register s i)
  | grant (s) (i) (g) (live : (s.accounts i).live = true)
      (fits : Authorized p (grant s i g)) : Step p s (grant s i g)
  | refuse (s) : Step p s s
  | retain (s) : Step p s (retain s)
  | retire (s) (i) (live : (s.accounts i).live = true)
      (empty : (s.accounts i).held = 0) : Step p s (retire s i)
  | recover (s) (giver receiver) (x) (ready : CanRecover s giver receiver x) :
      Step p s (recover p s giver receiver x)
  | holdings (s) (i) (h) (live : (s.accounts i).live = true) :
      Step p s (holdings s i h)
  | background (s) (b) : Step p s { s with background := b }

inductive Reachable {n} (p : Policy n) : State n → Prop where
  | start (fits : p.margin ≤ p.limit) : Reachable p (initial n)
  | next {s t} (before : Reachable p s) (step : Step p s t) : Reachable p t

end ReCoverContract
