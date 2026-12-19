-- Chapter 7, section 7.11: the AnTT examples written in Lean 4, for comparison. Check with `lean Compare.lean`
-- It uses no Mathlib, only Lean itself.

-- Defining functions
def add (a b : Nat) : Nat := a + b

def double : Nat → Nat := fun n => n * 2

example : add 3 4 = 7 := rfl

-- A recursive function (pattern matching)
def sum : List Nat → Nat
  | [] => 0
  | x :: rest => x + sum rest

-- Induction: Lean uses induction in tactic mode (by ...)
theorem sum_append (xs ys : List Nat) : sum (xs ++ ys) = sum xs + sum ys := by
  induction xs with
  | nil => simp [sum]
  | cons x xs ih => simp [sum, ih, Nat.add_assoc]

-- The same theorem can also be written as a recursive function (closer to how AnTT does it)
theorem sum_append' : (xs ys : List Nat) → sum (xs ++ ys) = sum xs + sum ys
  | [], ys => by simp [sum]
  | x :: xs, ys => by simp [sum, sum_append' xs ys, Nat.add_assoc]

-- Arithmetic
theorem lt_le (a b : Nat) (h : a < b) : a ≤ b := by omega

-- if expressions and case splits
def larger (x y : Nat) : Nat := if x < y then y else x

theorem larger_comm (a b : Nat) : larger a b = larger b a := by
  unfold larger
  split <;> split <;> omega

-- Predicates and existence
def IsEven (n : Nat) : Prop := ∃ k, n = k + k

example : IsEven 6 := ⟨3, rfl⟩

-- Trees and mirror
inductive Tree (α : Type) where
  | leaf : Tree α
  | node : Tree α → α → Tree α → Tree α

def Tree.mirror {α : Type} : Tree α → Tree α
  | .leaf => .leaf
  | .node l x r => .node r.mirror x l.mirror

theorem Tree.mirror_mirror {α : Type} (t : Tree α) : t.mirror.mirror = t := by
  induction t with
  | leaf => rfl
  | node l x r ihl ihr => simp [Tree.mirror, ihl, ihr]
