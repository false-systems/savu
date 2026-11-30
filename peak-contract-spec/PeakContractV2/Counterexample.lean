import PeakContractV2.Model

namespace PeakContractV2

def source : Fin 2 := ⟨0, Nat.zero_lt_succ 1⟩
def destination : Fin 2 := ⟨1, Nat.lt_succ_self 1⟩
def oneByteLimit : Policy := ⟨1, 0⟩

def forward0 := initial 2
def forward1 := register forward0 source 1 0
def forward2 := register forward1 destination 2 0
def forward3 := grant forward2 source 1
def forward4 := environment forward3 source 1
def forward5 := transfer forward4 source destination
def forward6 := environment forward5 destination 2

theorem forwardInitial : Reachable oneByteLimit forward0 :=
  .initial (by decide)

theorem forwardRegisterSource : Step oneByteLimit forward0 forward1 :=
  .register _ _ _ _ (by decide) (by decide) (by decide) (by decide)

theorem forwardRegisterDestination : Step oneByteLimit forward1 forward2 :=
  .register _ _ _ _ (by decide) (by decide) (by decide) (by decide)

theorem forwardGrant : Step oneByteLimit forward2 forward3 :=
  .grant _ _ _ (by decide) (by decide)

theorem forwardHold : Step oneByteLimit forward3 forward4 :=
  .environment _ _ _ (by decide)

theorem forwardTransfer : Step oneByteLimit forward4 forward5 :=
  .transfer _ _ _ (by decide)

theorem forwardGrow : Step oneByteLimit forward5 forward6 :=
  .environment _ _ _ (by decide)

theorem beforeTransferReachable : Reachable oneByteLimit forward4 :=
  .next (.next (.next (.next forwardInitial forwardRegisterSource)
    forwardRegisterDestination) forwardGrant) forwardHold

theorem afterTransferReachable : Reachable oneByteLimit forward5 :=
  .next beforeTransferReachable forwardTransfer

theorem afterGrowthReachable : Reachable oneByteLimit forward6 :=
  .next afterTransferReachable forwardGrow

/-- Even the entire forward trace respects the consumer/background envelope. -/
theorem forwardEnvelopes :
    ∀ s ∈ [forward0, forward1, forward2, forward3, forward4, forward5, forward6],
      Envelope oneByteLimit s := by
  intro s member
  cases member with
  | head => decide
  | tail _ member =>
    cases member with
    | head => decide
    | tail _ member =>
      cases member with
      | head => decide
      | tail _ member =>
        cases member with
        | head => decide
        | tail _ member =>
          cases member with
          | head => decide
          | tail _ member =>
            cases member with
            | head => decide
            | tail _ member =>
              cases member with
              | head => decide
              | tail _ member => cases member

theorem forwardBeforeAuthorized : Authorized oneByteLimit forward4 := by decide

theorem forwardChargeChanges :
    ledger forward4 = 1 ∧ ledger forward5 = 2 ∧
    trueCharge forward4 = 1 ∧ trueCharge forward5 = 1 := by decide

theorem transferBreaksAuthorization : ¬ Authorized oneByteLimit forward5 := by decide

theorem growthBreaksSafety : ¬ trueCharge forward6 ≤ oneByteLimit.limit := by decide

theorem authorizationRefuted : ¬ AuthorizationClaim := by
  intro claimed
  exact transferBreaksAuthorization (claimed oneByteLimit forward5 afterTransferReachable)

theorem safetyRefuted : ¬ SafetyClaim := by
  intro claimed
  exact growthBreaksSafety (claimed oneByteLimit forward6 afterGrowthReachable (by decide))

/-- Reversing the unequal factors loses envelope coverage immediately. -/
def twoByteLimit : Policy := ⟨2, 0⟩
def reverse1 := register (initial 2) source 2 0
def reverse2 := register reverse1 destination 1 0
def reverse3 := grant reverse2 source 1
def reverse4 := environment reverse3 source 2
def reverse5 := transfer reverse4 source destination

theorem reverseBeforeReachable : Reachable twoByteLimit reverse4 :=
  .next (.next (.next (.next (.initial (by decide))
    (.register _ _ _ _ (by decide) (by decide) (by decide) (by decide)))
    (.register _ _ _ _ (by decide) (by decide) (by decide) (by decide)))
    (.grant _ _ _ (by decide) (by decide)))
    (.environment _ _ _ (by decide))

theorem reverseTransfer : Step twoByteLimit reverse4 reverse5 :=
  .transfer _ _ _ (by decide)

theorem reverseBeforeEnvelope : Envelope twoByteLimit reverse4 := by decide

theorem reverseNumbers :
    ledger reverse4 = 2 ∧ ledger reverse5 = 1 ∧
    trueCharge reverse4 = 2 ∧ trueCharge reverse5 = 2 := by decide

theorem reverseBreaksEnvelope : ¬ Envelope twoByteLimit reverse5 := by decide

theorem transferEnvelopeRefuted : ¬ TransferEnvelopeClaim := by
  intro claimed
  exact reverseBreaksEnvelope
    (claimed twoByteLimit reverse4 source destination (by decide) reverseBeforeEnvelope)

end PeakContractV2
