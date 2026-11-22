import ReCoverContract.Facts

namespace ReCoverContract

def unitTerms : Terms := ⟨1, 1, 0, by decide, by decide⟩
def doubleTerms : Terms := ⟨2, 1, 0, by decide, by decide⟩
def countTerms : Terms := ⟨67, 30, 0, by decide, by decide⟩
def giver : Fin 2 := 0
def receiver : Fin 2 := 1
def forwardPolicy : Policy 2 := ⟨1, 0, fun i => if i = giver then unitTerms else doubleTerms⟩
def reversePolicy : Policy 2 := ⟨2, 0, fun i => if i = giver then doubleTerms else unitTerms⟩
def registeredA := register (initial 2) giver
def registeredBoth := register registeredA receiver
def grantedA := grant registeredBoth giver 1
def forwardBefore := holdings grantedA giver 1
def reverseBefore := holdings grantedA giver 2

theorem forwardReachable : Reachable forwardPolicy forwardBefore :=
  .next (.next (.next (.next (.start (by decide))
    (.register _ _ (by decide) (by decide) (by decide)))
    (.register _ _ (by decide) (by decide) (by decide)))
    (.grant _ _ _ (by decide) (by decide)))
    (.holdings _ _ _ (by decide))

theorem reverseReachable : Reachable reversePolicy reverseBefore :=
  .next (.next (.next (.next (.start (by decide))
    (.register _ _ (by decide) (by decide) (by decide)))
    (.register _ _ (by decide) (by decide) (by decide)))
    (.grant _ _ _ (by decide) (by decide)))
    (.holdings _ _ _ (by decide))

theorem forwardRefused :
    Envelope forwardPolicy forwardBefore ∧
    ¬ Authorized forwardPolicy (candidate forwardPolicy forwardBefore giver receiver 1) ∧
    recover forwardPolicy forwardBefore giver receiver 1 = forwardBefore := by
  constructor
  · decide
  constructor
  · decide
  · rfl

theorem reverseGrantedWithRiseTwo :
    Envelope reversePolicy reverseBefore ∧
    Authorized reversePolicy (candidate reversePolicy reverseBefore giver receiver 2) ∧
    ((recover reversePolicy reverseBefore giver receiver 2).accounts receiver).peak = 2 := by
  decide

theorem reversePostEnvelope :
    Envelope reversePolicy (recover reversePolicy reverseBefore giver receiver 2) := by decide

theorem forwardRecoveryStep : Step forwardPolicy forwardBefore
    (recover forwardPolicy forwardBefore giver receiver 1) :=
  .recover _ _ _ _ (by unfold CanRecover; decide)

theorem reverseRecoveryStep : Step reversePolicy reverseBefore
    (recover reversePolicy reverseBefore giver receiver 2) :=
  .recover _ _ _ _ (by unfold CanRecover; decide)

theorem reverseAfterReachable : Reachable reversePolicy
    (recover reversePolicy reverseBefore giver receiver 2) :=
  .next reverseReachable reverseRecoveryStep

theorem rationalExample :
    capacity countTerms 1 = 2 ∧ rounded countTerms 1 = 3 ∧
    needed countTerms 2 = 1 ∧ needed countTerms 3 = 2 := by decide

/-- Deliberately invalid retirement: the notification is not a zero-holdings proof. -/
def unregisterPolicy : Policy 2 := ⟨1, 0, fun _ => unitTerms⟩
def notificationBefore := holdings grantedA giver 1
def retiredOnNotification := retire notificationBefore giver
def grantAfterBadRetirement := grant retiredOnNotification receiver 1
def holdAfterBadRetirement := holdings grantAfterBadRetirement receiver 1

theorem notificationBeforeReachable : Reachable unregisterPolicy notificationBefore :=
  .next (.next (.next (.next (.start (by decide))
    (.register _ _ (by decide) (by decide) (by decide)))
    (.register _ _ (by decide) (by decide) (by decide)))
    (.grant _ _ _ (by decide) (by decide)))
    (.holdings _ _ _ (by decide))

theorem retirementOnUnregistration :
    Envelope unregisterPolicy notificationBefore ∧
    (notificationBefore.accounts giver).held = 1 ∧
    Authorized unregisterPolicy retiredOnNotification ∧
    ¬ Envelope unregisterPolicy retiredOnNotification ∧
    trueCharge retiredOnNotification = 1 ∧
    Authorized unregisterPolicy grantAfterBadRetirement ∧
    trueCharge holdAfterBadRetirement = 2 ∧
    ¬ Envelope unregisterPolicy holdAfterBadRetirement := by decide

theorem nextGrantAfterBadRetirement :
    Step unregisterPolicy retiredOnNotification grantAfterBadRetirement :=
  .grant _ _ _ (by decide) (by decide)

end ReCoverContract
