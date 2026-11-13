import Savu.Settle
import Savu.Lists

/-!
# Facts about settling counters

Steps toward `settle_exact` and `settle_bound` in `Savu/Theorems.lean`.
-/

namespace Savu

theorem addLocal_sum (T held bytes : Nat) :
    (addLocal T held bytes).1 + (addLocal T held bytes).2 = held + bytes := by
  unfold addLocal; split <;> simp

theorem addLocal_le (T held bytes : Nat) : (addLocal T held bytes).1 ≤ T := by
  unfold addLocal; split <;> simp <;> omega

theorem added_cons (e : Event) (evs : List Event) :
    added (e :: evs) = added [e] + added evs := by
  cases e <;> simp [added]

namespace Settle

theorem apply_threshold (s : Settle) (e : Event) :
    (s.apply e).threshold = s.threshold := by
  cases e <;> simp only [apply] <;> split <;> rfl

theorem apply_length (s : Settle) (e : Event) :
    (s.apply e).locals.length = s.locals.length := by
  cases e <;> simp only [apply] <;> split <;> simp

theorem apply_exact (s : Settle) (e : Event) (h : e.thread < s.locals.length) :
    (s.apply e).global + (s.apply e).locals.sum = s.global + s.locals.sum + added [e] := by
  cases e with
  | add t n =>
    simp only [Event.thread] at h
    simp only [apply, h, dite_true, added]
    have := sum_set s.locals t h (addLocal s.threshold s.locals[t] n).1
    have := addLocal_sum s.threshold s.locals[t] n
    omega
  | exit t =>
    simp only [Event.thread] at h
    simp only [apply, h, dite_true, added]
    have := sum_set s.locals t h 0
    omega

theorem apply_bounded (s : Settle) (e : Event) (hb : ∀ x ∈ s.locals, x ≤ s.threshold) :
    ∀ x ∈ (s.apply e).locals, x ≤ (s.apply e).threshold := by
  rw [apply_threshold]
  cases e with
  | add t n =>
    simp only [apply]
    split
    · intro x hx
      rcases List.mem_or_eq_of_mem_set hx with hx | rfl
      · exact hb x hx
      · exact addLocal_le ..
    · exact hb
  | exit t =>
    simp only [apply]
    split
    · intro x hx
      rcases List.mem_or_eq_of_mem_set hx with hx | rfl
      · exact hb x hx
      · exact Nat.zero_le _
    · exact hb

theorem run_cons (s : Settle) (e : Event) (evs : List Event) :
    s.run (e :: evs) = (s.apply e).run evs := rfl

theorem run_exact (s : Settle) (evs : List Event) (h : ∀ e ∈ evs, e.thread < s.locals.length) :
    (s.run evs).global + (s.run evs).locals.sum = s.global + s.locals.sum + added evs := by
  induction evs generalizing s with
  | nil => simp [run, added]
  | cons e es ih =>
    rw [run_cons, added_cons]
    have he := apply_exact s e (h e (List.mem_cons_self ..))
    have := ih (s.apply e) fun e' he' => by
      rw [apply_length]; exact h e' (List.mem_cons_of_mem _ he')
    omega

theorem run_bounded (s : Settle) (evs : List Event) (hb : ∀ x ∈ s.locals, x ≤ s.threshold) :
    (∀ x ∈ (s.run evs).locals, x ≤ (s.run evs).threshold) ∧
      (s.run evs).locals.length = s.locals.length ∧ (s.run evs).threshold = s.threshold := by
  induction evs generalizing s with
  | nil => exact ⟨hb, rfl, rfl⟩
  | cons e es ih =>
    rw [run_cons]
    obtain ⟨h1, h2, h3⟩ := ih (s.apply e) (apply_bounded s e hb)
    exact ⟨h1, by rw [h2, apply_length], by rw [h3, apply_threshold]⟩

end Settle

end Savu
