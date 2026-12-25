with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Johnson
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   use type U.Note_Kind;
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Coefficient_64 : constant Long_Float := 0.002;
   Coefficient    : constant Real := Real (Coefficient_64);

   --  Keep IEEE intermediates out of the elementary function contracts.
   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Power (Base, Exponent : Real) return Real;
   function Curve (E, Sigma_02, N : Real) return Result;
   function Stress_Inputs (Yield_Stress, E, Slenderness : Real) return Result;
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result;

   --  Rust check_positive / check_nonnegative: finite first, then sign.
   function Check
     (Name : String; Value : Real; Zero_Ok : Boolean) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif Value < 0.0 or else (Value = 0.0 and then not Zero_Ok)
       then
         (False,
          Invalid
            (Name,
             (if Zero_Ok
              then "must be finite and not negative"
              else "must be finite and greater than 0")))
       else (True, Value));

   --  Rust libm pow in binary64, then rounded to Real.
   function Power (Base, Exponent : Real) return Real is
   begin
      return Real (Math64."**" (Long_Float (Base), Long_Float (Exponent)));
   exception
      when Constraint_Error =>
         return H.Infinity;
   end Power;

   function Curve (E, Sigma_02, N : Real) return Result is
      R : Result := Check ("e", E, False);
   begin
      if R.Success then
         R := Check ("sigma_02", Sigma_02, False);
      end if;
      if R.Success and then not H.Is_Finite (N) then
         return (False, Invalid ("n", "must be finite"));
      elsif R.Success and then N <= 1.0 then
         return (False, Invalid ("n", "must be finite and greater than 1"));
      end if;
      return R;
   end Curve;

   function Johnson_Transition (Yield_Stress, E : Real) return Result is
      R      : Result := Check ("yield_stress", Yield_Stress, False);
      Direct : Real;
   begin
      if R.Success then
         R := Check ("e", E, False);
      end if;
      if not R.Success then
         return R;
      end if;
      Direct := H.Pi * Sqrt (2.0 * E) / Sqrt (Yield_Stress);
      if H.Is_Finite (Direct) then
         return Finite (Direct);
      end if;
      --  2 * E or the numerator overflowed: divide the square roots first.
      return Finite (H.Pi * Sqrt (2.0) * (Sqrt (E) / Sqrt (Yield_Stress)));
   end Johnson_Transition;

   function Stress_Inputs (Yield_Stress, E, Slenderness : Real) return Result
   is
      R : Result := Check ("yield_stress", Yield_Stress, False);
   begin
      if R.Success then
         R := Check ("e", E, False);
      end if;
      if R.Success then
         R := Check ("slenderness", Slenderness, True);
      end if;
      return R;
   end Stress_Inputs;

   function Johnson_Stress (Yield_Stress, E, Slenderness : Real) return Result
   is
      R    : constant Result := Stress_Inputs (Yield_Stress, E, Slenderness);
      Lt   : Result;
      T, Q : Real;
   begin
      if not R.Success then
         return R;
      end if;
      Lt := Finite (H.Pi * Sqrt (2.0 * E) / Sqrt (Yield_Stress));
      if not Lt.Success then
         return Lt;
      elsif Slenderness <= Lt.Value then
         T := Slenderness / Lt.Value;
         return Finite (Yield_Stress * (1.0 - 0.5 * T * T));
      end if;
      Q := H.Pi / Slenderness;
      return Finite (Q * Q * E);
   end Johnson_Stress;

   function Rankine_Stress (Yield_Stress, E, Slenderness : Real) return Result
   is
      R : constant Result := Stress_Inputs (Yield_Stress, E, Slenderness);
      Q : Real;
   begin
      if not R.Success then
         return R;
      end if;
      Q := Slenderness / H.Pi;
      return Finite (Yield_Stress / (1.0 + Yield_Stress / E * Q * Q));
   end Rankine_Stress;

   function Tangent_Modulus (E, Sigma_02, N, Sigma : Real) return Result is
      R : Result := Curve (E, Sigma_02, N);
      A : Real;
      D : Result;
   begin
      if R.Success then
         R := Check ("sigma", Sigma, True);
      end if;
      if not R.Success then
         return R;
      elsif Sigma = 0.0 then
         return (True, E);
      end if;
      A := Coefficient * N;
      D :=
        Finite (1.0 + A * (E / Sigma_02) * Power (Sigma / Sigma_02, N - 1.0));
      return (if D.Success then Finite (E / D.Value) else D);
   end Tangent_Modulus;

   --  Rust bisection keeps the endpoint with smaller residual at adjacency.
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result
   is
      A     : constant Real := 0.0;
      Lo    : Real := A;
      B     : Real := Hi;
      FA    : Real := F (Lo);
      FB    : Real := F (B);
      M, FM : Real;
   begin
      if FA = 0.0 then
         return Finite (Lo);
      elsif FB = 0.0 then
         return Finite (B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (False, Not_Converged_Error (0));
      end if;
      for Step in 0 .. 2199 loop
         M := Lo + (B - Lo) * 0.5;
         if M <= Lo or else M >= B then
            return Finite ((if abs FA <= abs FB then Lo else B));
         end if;
         FM := F (M);
         if FM < 0.0 then
            Lo := M;
            FA := FM;
         elsif FM > 0.0 then
            B := M;
            FB := FM;
         elsif FM = 0.0 then
            return Finite (M);
         else
            return
              (False, Not_Converged_Error (Interfaces.Unsigned_32 (Step)));
         end if;
      end loop;
      return (False, Not_Converged_Error (2200));
   end Bisect;

   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : Real) return Result
   is
      R      : Result := Curve (E, Sigma_02, N);
      A, Q   : Real;
      Target : Result;
      Hi     : Result;
      function Residual (Sigma : Real) return Real
      is (Sigma / E + A * Power (Sigma / Sigma_02, N) - Target.Value);
   begin
      if R.Success then
         R := Check ("slenderness", Slenderness, False);
      end if;
      if not R.Success then
         return R;
      end if;
      A := Coefficient * N;
      Q := H.Pi / Slenderness;
      Target := Finite (Q * Q);
      if not Target.Success then
         return Target;
      end if;
      Hi :=
        Finite
          (H.Min
             (Target.Value * E, Sigma_02 * Power (Target.Value / A, 1.0 / N)));
      return (if Hi.Success then Bisect (Residual'Access, Hi.Value) else Hi);
   end Tangent_Modulus_Stress;

   --  Shared end of the uncertain calls. Plain is the plain result, G the
   --  gradient from the nominal values, Note the warning already found.
   function Finish
     (Names : String;
      Us    : U.Vector;
      Plain : Result;
      G     : U.Vector;
      Corr  : U.Matrix;
      Note  : U.Note) return U.Output;
   function Finish
     (Names : String;
      Us    : U.Vector;
      Plain : Result;
      G     : U.Vector;
      Corr  : U.Matrix;
      Note  : U.Note) return U.Output
   is
      Sd     : Real;
      Finite : Boolean := True;
   begin
      U.Check_Std_Dev (Names, Us);
      if not Plain.Success then
         raise U.Invalid_Input with Display (Plain.Fault);
      end if;
      for K in G'Range loop
         Finite := Finite and then H.Is_Finite (G (K));
      end loop;
      Sd := (if Finite then U.Combine (G, Us, Corr) else H.Infinity);
      if not H.Is_Finite (Sd) then
         return
           (Count    => G'Length,
            Plain    => Plain.Value,
            Std_Dev  => 0.0,
            Gradient => [1 .. G'Length => 0.0],
            Note     =>
              U.Unavailable_Note
                ("input gradient or propagated std_dev is not finite"));
      end if;
      return
        (Count    => G'Length,
         Plain    => Plain.Value,
         Std_Dev  => Sd,
         Gradient => G,
         Note     => Note);
   end Finish;

   Clear : constant U.Note := (Kind => U.None, Length => 0, Text => <>);

   function Unavailable_Output
     (Count : Positive; Plain : Real; Reason : String) return U.Output
   is (Count    => Count,
       Plain    => Plain,
       Std_Dev  => 0.0,
       Gradient => [1 .. Count => 0.0],
       Note     => U.Unavailable_Note (Reason));

   --  First warning of the inputs with a std_dev: nominal -/+ 2 std_dev
   --  leaves value > Low (or value >= Low when Closed).
   function Limit
     (Name : String; V, Sd, Low : Real; Closed : Boolean) return U.Note
   is (if Sd > 0.0
         and then (if Closed then V - 2.0 * Sd < Low else V - 2.0 * Sd <= Low)
       then U.Near_Limit_Note (Name)
       else Clear);

   function First (A, B : U.Note) return U.Note
   is (if A.Kind = U.None then B else A);

   function Johnson_Transition
     (Yield_Stress, E : U.Measured; Corr : U.Matrix) return U.Output
   is
      Us : constant U.Vector := [Yield_Stress.Std_Dev, E.Std_Dev];
      F  : constant Result := Johnson_Transition (Yield_Stress.Value, E.Value);
      Sy : constant Real := Yield_Stress.Value;
      Ee : constant Real := E.Value;
      Lt : Real;
   begin
      if not F.Success then
         return Finish ("yield_stress,e", Us, F, [0.0, 0.0], Corr, Clear);
      end if;
      Lt := H.Pi * Sqrt (2.0 * Ee / Sy);
      return
        Finish
          ("yield_stress,e",
           Us,
           F,
           [-Lt / (2.0 * Sy), Lt / (2.0 * Ee)],
           Corr,
           First
             (Limit ("yield_stress", Sy, Us (1), 0.0, False),
              Limit ("e", Ee, Us (2), 0.0, False)));
   end Johnson_Transition;
   function Johnson_Transition (Yield_Stress, E : U.Measured) return U.Output
   is (Johnson_Transition (Yield_Stress, E, U.Identity (2)));

   function Johnson_Stress
     (Yield_Stress, E, Slenderness : U.Measured; Corr : U.Matrix)
      return U.Output
   is
      Names                                  : constant String :=
        "yield_stress,e,slenderness";
      Us                                     : constant U.Vector :=
        [Yield_Stress.Std_Dev, E.Std_Dev, Slenderness.Std_Dev];
      F                                      : constant Result :=
        Johnson_Stress (Yield_Stress.Value, E.Value, Slenderness.Value);
      Sy                                     : constant Real :=
        Yield_Stress.Value;
      Ee                                     : constant Real := E.Value;
      L                                      : constant Real :=
        Slenderness.Value;
      Lt, Sigma, Step, Ua, Ub, Scale, Factor : Real;
      Parabola, Euler, Chosen, Seam_G        : U.Vector (1 .. 3);
      Pi2                                    : constant Real := H.Pi * H.Pi;
      Note                                   : U.Note;
   begin
      if not F.Success then
         return Finish (Names, Us, F, [0.0, 0.0, 0.0], Corr, Clear);
      end if;
      Lt := H.Pi * Sqrt (2.0 * Ee / Sy);
      Parabola :=
        [1.0 - Sy * L * L / (2.0 * Pi2 * Ee),
         Sy * Sy * L * L / (4.0 * Pi2 * Ee * Ee),
         -Sy * Sy * L / (2.0 * Pi2 * Ee)];
      if L = 0.0 then
         Euler := [0.0, H.Infinity, -H.Infinity];
      else
         Euler := [0.0, Pi2 / (L * L), -2.0 * Pi2 * Ee / (L * L * L)];
      end if;
      Note :=
        First
          (First
             (Limit ("yield_stress", Sy, Us (1), 0.0, False),
              Limit ("e", Ee, Us (2), 0.0, False)),
           Limit ("slenderness", L, Us (3), 0.0, True));
      Seam_G := [Lt / (2.0 * Sy), -Lt / (2.0 * Ee), 1.0];
      Sigma := U.Combine (Seam_G, Us, Corr);
      if Sigma > 0.0 and then abs (L - Lt) <= 2.0 * Sigma then
         if not (H.Is_Finite (Euler (2)) and then H.Is_Finite (Euler (3))) then
            return
              Unavailable_Output
                (3,
                 F.Value,
                 "slenderness: the Euler side has no finite slope at"
                 & " slenderness 0");
         end if;
         --  Step of the output across the seam, where the formulas meet.
         Step :=
           abs (Sy
                - Sy * Sy * Lt * Lt / (4.0 * Pi2 * Ee)
                - Pi2 * Ee / (Lt * Lt));
         if Step <= 1.0E-12 * abs F.Value then
            Step := 0.0;
         end if;
         Ua := U.Combine (Parabola, Us, Corr);
         Ub := U.Combine (Euler, Us, Corr);
         if Ua >= Ub then
            Chosen := Parabola;
            Scale := Ua;
         else
            Chosen := Euler;
            Scale := Ub;
         end if;
         if not H.Is_Finite (Step) or else Step > 0.01 * Scale then
            return
              Unavailable_Output
                (3,
                 F.Value,
                 "jump across a formula seam within two standard deviations");
         end if;
         Factor := (if Scale > 0.0 then (Scale + Step) / Scale else 1.0);
         for K in Chosen'Range loop
            Chosen (K) := Chosen (K) * Factor;
         end loop;
         return
           Finish
             (Names, Us, F, Chosen, Corr, U.Near_Limit_Note ("slenderness"));
      end if;
      return
        Finish
          (Names, Us, F, (if L <= Lt then Parabola else Euler), Corr, Note);
   end Johnson_Stress;
   function Johnson_Stress
     (Yield_Stress, E, Slenderness : U.Measured) return U.Output
   is (Johnson_Stress (Yield_Stress, E, Slenderness, U.Identity (3)));

   function Rankine_Stress
     (Yield_Stress, E, Slenderness : U.Measured; Corr : U.Matrix)
      return U.Output
   is
      Names : constant String := "yield_stress,e,slenderness";
      Us    : constant U.Vector :=
        [Yield_Stress.Std_Dev, E.Std_Dev, Slenderness.Std_Dev];
      F     : constant Result :=
        Rankine_Stress (Yield_Stress.Value, E.Value, Slenderness.Value);
      Sy    : constant Real := Yield_Stress.Value;
      Ee    : constant Real := E.Value;
      L     : constant Real := Slenderness.Value;
      Pi2   : constant Real := H.Pi * H.Pi;
      D, D2 : Real;
   begin
      if not F.Success then
         return Finish (Names, Us, F, [0.0, 0.0, 0.0], Corr, Clear);
      end if;
      D := 1.0 + Sy * L * L / (Pi2 * Ee);
      D2 := D * D;
      return
        Finish
          (Names,
           Us,
           F,
           [1.0 / D2,
            Sy * Sy * L * L / (Pi2 * Ee * Ee * D2),
            -2.0 * Sy * Sy * L / (Pi2 * Ee * D2)],
           Corr,
           First
             (First
                (Limit ("yield_stress", Sy, Us (1), 0.0, False),
                 Limit ("e", Ee, Us (2), 0.0, False)),
              Limit ("slenderness", L, Us (3), 0.0, True)));
   end Rankine_Stress;
   function Rankine_Stress
     (Yield_Stress, E, Slenderness : U.Measured) return U.Output
   is (Rankine_Stress (Yield_Stress, E, Slenderness, U.Identity (3)));

   function Tangent_Modulus
     (E, Sigma_02, N, Sigma : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names           : constant String := "e,sigma_02,n,sigma";
      Us              : constant U.Vector :=
        [E.Std_Dev, Sigma_02.Std_Dev, N.Std_Dev, Sigma.Std_Dev];
      F               : constant Result :=
        Tangent_Modulus (E.Value, Sigma_02.Value, N.Value, Sigma.Value);
      Ee              : constant Real := E.Value;
      Proof           : constant Real := Sigma_02.Value;
      Nn              : constant Real := N.Value;
      S               : constant Real := Sigma.Value;
      Q, B, D2, Slope : Real;
      Note            : U.Note;
   begin
      if not F.Success then
         return Finish (Names, Us, F, [0.0, 0.0, 0.0, 0.0], Corr, Clear);
      end if;
      Note :=
        First
          (First
             (Limit ("e", Ee, Us (1), 0.0, False),
              Limit ("sigma_02", Proof, Us (2), 0.0, False)),
           First
             (Limit ("n", Nn, Us (3), 1.0, True),
              Limit ("sigma", S, Us (4), 0.0, True)));
      if S = 0.0 then
         if Nn > 2.0 then
            Slope := 0.0;
         elsif Nn < 2.0 then
            if Us (4) > 0.0 then
               return
                 Unavailable_Output
                   (4,
                    F.Value,
                    "sigma: the slope in sigma is infinite at sigma = 0"
                    & " for n < 2");
            end if;
            Slope := 0.0;
         else
            Slope := -Ee * Ee * 0.004 / (Proof * Proof);
         end if;
         return Finish (Names, Us, F, [1.0, 0.0, 0.0, Slope], Corr, Note);
      end if;
      Q := S / Proof;
      B := 0.002 * Nn * (Ee / Proof) * Power (Q, Nn - 1.0);
      D2 := (1.0 + B) * (1.0 + B);
      return
        Finish
          (Names,
           Us,
           F,
           [1.0 / D2,
            Ee * Nn * B / (Proof * D2),
            -Ee * B * (1.0 / Nn + Math.Log (Q)) / D2,
            -Ee * (Nn - 1.0) * B / (S * D2)],
           Corr,
           Note);
   end Tangent_Modulus;
   function Tangent_Modulus
     (E, Sigma_02, N, Sigma : U.Measured) return U.Output
   is (Tangent_Modulus (E, Sigma_02, N, Sigma, U.Identity (4)));

   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : U.Measured; Corr : U.Matrix)
      return U.Output
   is
      Names           : constant String := "e,sigma_02,n,slenderness";
      Us              : constant U.Vector :=
        [E.Std_Dev, Sigma_02.Std_Dev, N.Std_Dev, Slenderness.Std_Dev];
      F               : constant Result :=
        Tangent_Modulus_Stress
          (E.Value, Sigma_02.Value, N.Value, Slenderness.Value);
      Ee              : constant Real := E.Value;
      Proof           : constant Real := Sigma_02.Value;
      Nn              : constant Real := N.Value;
      L               : constant Real := Slenderness.Value;
      Pi2             : constant Real := H.Pi * H.Pi;
      S, R, Rn, P, Fs : Real;
      Fx              : U.Vector (1 .. 4);
      G               : U.Vector (1 .. 4);
   begin
      if not F.Success then
         return Finish (Names, Us, F, [0.0, 0.0, 0.0, 0.0], Corr, Clear);
      end if;
      --  Implicit derivative of the equation that is solved, at the root.
      S := F.Value;
      R := S / Proof;
      Rn := Power (R, Nn);
      P := 0.002 * Nn * Rn;
      Fs := 1.0 / Ee + Nn * P / S;
      Fx :=
        [-S / (Ee * Ee),
         -Nn * P / Proof,
         0.002 * Rn + P * Math.Log (R),
         2.0 * Pi2 / (L * L * L)];
      for K in G'Range loop
         G (K) := -Fx (K) / Fs;
      end loop;
      return
        Finish
          (Names,
           Us,
           F,
           G,
           Corr,
           First
             (First
                (Limit ("e", Ee, Us (1), 0.0, False),
                 Limit ("sigma_02", Proof, Us (2), 0.0, False)),
              First
                (Limit ("n", Nn, Us (3), 1.0, True),
                 Limit ("slenderness", L, Us (4), 0.0, True))));
   end Tangent_Modulus_Stress;
   function Tangent_Modulus_Stress
     (E, Sigma_02, N, Slenderness : U.Measured) return U.Output
   is (Tangent_Modulus_Stress (E, Sigma_02, N, Slenderness, U.Identity (4)));
end Ricemath_Stability.Johnson;
