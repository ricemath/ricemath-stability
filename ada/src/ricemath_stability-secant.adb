with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Secant
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Not_Negative : constant String := "must be finite and not negative";
   Positive_Msg : constant String := "must be finite and greater than 0";
   Euler_Msg    : constant String := "must be less than the Euler stress";

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Bad (Name, Reason : String) return Result
   is (False, Invalid (Name, Reason));

   --  Rust check_positive: finite first, then greater than zero.
   function Positive (Name : String; V : Real) return Result
   is (if not H.Is_Finite (V)
       then Bad (Name, "must be finite")
       elsif V > 0.0
       then (True, 0.0)
       else Bad (Name, Positive_Msg));

   --  Rust check_nonnegative: finite first, then not negative.
   function Nonnegative (Name : String; V : Real) return Result
   is (if not H.Is_Finite (V)
       then Bad (Name, "must be finite")
       elsif V >= 0.0
       then (True, 0.0)
       else Bad (Name, Not_Negative));

   --  First failure wins: the checks keep the Rust order.
   function Pick (A, B, C, D : Result) return Result
   is (if not A.Success
       then A
       elsif not B.Success
       then B
       elsif not C.Success
       then C
       else D);
   subtype U32 is Interfaces.Unsigned_32;

   function Ends (A, B : Real) return Result;
   function Hypot (A, B : Real) return Real;
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result;

   --  Rust check_ends: ecc_b not negative, ecc_a finite, |ecc_a| <= ecc_b.
   function Ends (A, B : Real) return Result is
      R : constant Result := Nonnegative ("ecc_b", B);
   begin
      if not R.Success then
         return R;
      elsif not H.Is_Finite (A) then
         return Bad ("ecc_a", "must be finite");
      elsif abs A > B then
         return Bad ("ecc_a", "absolute value must not exceed ecc_b");
      end if;
      return (True, 0.0);
   end Ends;

   --  sqrt (a*a + b*b) without overflow in the squares.
   function Hypot (A, B : Real) return Real is
      X : constant Real := abs A;
      Y : constant Real := abs B;
      M : constant Real := H.Max (X, Y);
   begin
      return
        (if M = 0.0 or else not H.Is_Finite (M)
         then M
         else M * Math.Sqrt ((X / M) * (X / M) + (Y / M) * (Y / M)));
   end Hypot;

   --  Rust bisection keeps the endpoint with smaller residual at adjacency.
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result
   is
      A     : Real := 0.0;
      B     : Real := Hi;
      FA    : constant Real := F (A);
      FB    : constant Real := F (B);
      FLow  : Real := FA;
      FHigh : Real := FB;
      M, FM : Real;
   begin
      if FA = 0.0 then
         return Finite (A);
      elsif FB = 0.0 then
         return Finite (B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (False, Not_Converged_Error (0));
      end if;
      for Step in 0 .. 2199 loop
         M := A + (B - A) * 0.5;
         if M <= A or else M >= B then
            return Finite ((if abs FLow <= abs FHigh then A else B));
         end if;
         FM := F (M);
         if FM < 0.0 then
            A := M;
            FLow := FM;
         elsif FM > 0.0 then
            B := M;
            FHigh := FM;
         elsif FM = 0.0 then
            return Finite (M);
         else
            return (False, Not_Converged_Error (U32 (Step)));
         end if;
      end loop;
      return (False, Not_Converged_Error (2200));
   end Bisect;

   function Secant_Max_Stress (Sigma, E, Slenderness, Ecc : Real) return Result
   is
      R    : constant Result :=
        Pick
          (Nonnegative ("sigma", Sigma),
           Positive ("e", E),
           Positive ("slenderness", Slenderness),
           Nonnegative ("ecc", Ecc));
      U, C : Real;
   begin
      if not R.Success then
         return R;
      end if;
      U := Slenderness * 0.5 * Math.Sqrt (Sigma / E);
      C := Math.Cos (U);
      if U >= H.Frac_Pi_2 or else C <= 0.0 then
         return Bad ("sigma", Euler_Msg);
      end if;
      return Finite (Sigma * (1.0 + Ecc / C));
   end Secant_Max_Stress;

   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : Real) return Result
   is
      R0            : constant Result :=
        Pick
          (Positive ("yield_stress", Yield_Stress),
           Positive ("e", E),
           Positive ("slenderness", Slenderness),
           Positive ("ecc", Ecc));
      R             : Result := R0;
      Q, SE, Hi, Hw : Real;
      function G (S : Real) return Real;
      function G (S : Real) return Real is
      begin
         return
           (S - Yield_Stress) * Math.Cos (Hw * Math.Sqrt (S / E)) + S * Ecc;
      end G;
   begin
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / Slenderness;
      SE := Q * Q * E;
      Hi := H.Min (Yield_Stress, SE);
      Hw := Slenderness * 0.5;
      if G (Hi) <= 0.0 then
         return (True, Hi);
      end if;
      R := Bisect (G'Access, Hi);
      return (if R.Success then Finite (R.Value) else R);
   end Secant_Yield_Stress;

   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : Real) return Result
   is
      R                   : constant Result :=
        Pick
          (Nonnegative ("sigma", Sigma),
           Positive ("e", E),
           Positive ("slenderness", Slenderness),
           Ends (Ecc_A, Ecc_B));
      U, C, Sn, Beta, Amp : Real;
   begin
      if not R.Success then
         return R;
      elsif Ecc_A = Ecc_B then
         return Secant_Max_Stress (Sigma, E, Slenderness, Ecc_B);
      end if;
      U := Slenderness * 0.5 * Math.Sqrt (Sigma / E);
      C := Math.Cos (U);
      if U >= H.Frac_Pi_2 or else C <= 0.0 then
         return Bad ("sigma", Euler_Msg);
      end if;
      Sn := Math.Sin (U);
      Beta := Ecc_A / Ecc_B;
      if Beta > C * C - Sn * Sn then
         --  Hypot avoids cancellation in the radicand near beta = -1.
         Amp := Hypot ((1.0 + Beta) * Sn, (1.0 - Beta) * C) / (2.0 * Sn * C);
      else
         Amp := 1.0;
      end if;
      return Finite (Sigma * (1.0 + Ecc_B * Amp));
   end Secant_Max_Stress_Unequal;

   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : Real) return Result
   is
      R0          : constant Result :=
        Pick
          (Positive ("yield_stress", Yield_Stress),
           Positive ("e", E),
           Positive ("slenderness", Slenderness),
           Ends (Ecc_A, Ecc_B));
      R           : Result := R0;
      Q, Hi, Beta : Real;
      function G (S : Real) return Real;
      function G (S : Real) return Real is
         U  : constant Real := Slenderness * 0.5 * Math.Sqrt (S / E);
         Sn : constant Real := Math.Sin (U);
         C  : constant Real := Math.Cos (U);
      begin
         if Beta > C * C - Sn * Sn then
            return
              (S - Yield_Stress)
              * (2.0 * Sn * C)
              + S * Ecc_B * Hypot ((1.0 + Beta) * Sn, (1.0 - Beta) * C);
         else
            return (S - Yield_Stress) + S * Ecc_B;
         end if;
      end G;
   begin
      if not R.Success then
         return R;
      elsif Ecc_A = Ecc_B and then Ecc_B > 0.0 then
         return Secant_Yield_Stress (Yield_Stress, E, Slenderness, Ecc_B);
      end if;
      Q := H.Pi / Slenderness;
      Hi := H.Min (Yield_Stress, Q * Q * E);
      if Ecc_B = 0.0 or else Ecc_A = -Ecc_B then
         return Finite (H.Min (Hi, Yield_Stress / (1.0 + Ecc_B)));
      end if;
      Beta := Ecc_A / Ecc_B;
      if G (Hi) <= 0.0 then
         return Finite (Hi);
      end if;
      R := Bisect (G'Access, Hi);
      return (if R.Success then Finite (R.Value) else R);
   end Secant_Yield_Stress_Unequal;
   Slope_Reason : constant String := "the root has no finite single slope";

   --  Near_limit of sigma at the Euler stress: u reaches pi / 2.
   function Sigma_Upper (Sg, E, L, Sd : Real) return U.Note
   is (if Sd > 0.0
         and then L * 0.5 * Math.Sqrt ((Sg + 2.0 * Sd) / E) >= H.Frac_Pi_2
       then U.Near_Limit_Note ("sigma")
       else U.Clear);

   --  Near_limit of the ends: |ecc_a| <= ecc_b.
   function Ends_Note (A, B, Ua, Ub : Real) return U.Note
   is (if Ua > 0.0 and then abs A + 2.0 * Ua > B
       then U.Near_Limit_Note ("ecc_a")
       elsif Ub > 0.0 and then B - 2.0 * Ub < abs A
       then U.Near_Limit_Note ("ecc_b")
       else U.Clear);

   --  Amplification factor of unequal ends and its slopes in u and beta.
   procedure Amplification (Ux, Beta : Real; Amp, Amp_U, Amp_B : out Real);
   procedure Amplification (Ux, Beta : Real; Amp, Amp_U, Amp_B : out Real) is
      C  : constant Real := Math.Cos (Ux);
      Sn : constant Real := Math.Sin (Ux);
      Cc : constant Real := C * C - Sn * Sn;
   begin
      if Beta > Cc then
         declare
            D  : constant Real := 2.0 * Sn * C;
            Hh : constant Real := Hypot ((1.0 + Beta) * Sn, (1.0 - Beta) * C);
            Hu : constant Real := 2.0 * Beta * D / Hh;
         begin
            Amp := Hh / D;
            Amp_U := Hu / D - 2.0 * Hh * Cc / (D * D);
            Amp_B := (Beta - Cc) / (Hh * D);
         end;
      else
         Amp := 1.0;
         Amp_U := 0.0;
         Amp_B := 0.0;
      end if;
   end Amplification;

   function Secant_Max_Stress
     (Sigma, E, Slenderness, Ecc : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names : constant String := "sigma,e,slenderness,ecc";
      Us    : constant U.Vector :=
        [Sigma.Std_Dev, E.Std_Dev, Slenderness.Std_Dev, Ecc.Std_Dev];
   begin
      U.Check_Std_Dev (Names, Us);
      declare
         F : constant Result :=
           Secant_Max_Stress
             (Sigma.Value, E.Value, Slenderness.Value, Ecc.Value);
      begin
         if not F.Success then
            raise U.Invalid_Input with Display (F.Fault);
         end if;
         declare
            Sg : constant Real := Sigma.Value;
            Ev : constant Real := E.Value;
            L  : constant Real := Slenderness.Value;
            Ec : constant Real := Ecc.Value;
            Ux : constant Real := L * 0.5 * Math.Sqrt (Sg / Ev);
            C  : constant Real := Math.Cos (Ux);
            K  : constant Real := Ec * Math.Sin (Ux) * Ux / (C * C);
            N  : constant U.Note :=
              U.First
                (Sigma_Upper (Sg, Ev, L, Sigma.Std_Dev),
                 U.First
                   (U.Limit ("sigma", Sg, Sigma.Std_Dev, 0.0, True),
                    U.First
                      (U.Limit ("e", Ev, E.Std_Dev, 0.0, False),
                       U.First
                         (U.Limit
                            ("slenderness",
                             L,
                             Slenderness.Std_Dev,
                             0.0,
                             False),
                          U.Limit ("ecc", Ec, Ecc.Std_Dev, 0.0, True)))));
         begin
            return
              U.Finish
                (Names,
                 Us,
                 F.Value,
                 [1.0 + Ec / C + 0.5 * K,
                  -0.5 * Sg * K / Ev,
                  Sg * K / L,
                  Sg / C],
                 Corr,
                 N);
         end;
      end;
   end Secant_Max_Stress;
   function Secant_Max_Stress
     (Sigma, E, Slenderness, Ecc : U.Measured) return U.Output
   is (Secant_Max_Stress (Sigma, E, Slenderness, Ecc, U.Identity (4)));

   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : U.Measured; Corr : U.Matrix)
      return U.Output
   is
      Names : constant String := "yield_stress,e,slenderness,ecc";
      Us    : constant U.Vector :=
        [Yield_Stress.Std_Dev, E.Std_Dev, Slenderness.Std_Dev, Ecc.Std_Dev];
   begin
      U.Check_Std_Dev (Names, Us);
      declare
         F : constant Result :=
           Secant_Yield_Stress
             (Yield_Stress.Value, E.Value, Slenderness.Value, Ecc.Value);
      begin
         if not F.Success then
            raise U.Invalid_Input with Display (F.Fault);
         end if;
         declare
            Yv     : constant Real := Yield_Stress.Value;
            Ev     : constant Real := E.Value;
            L      : constant Real := Slenderness.Value;
            Ec     : constant Real := Ecc.Value;
            S      : constant Real := F.Value;
            Ux     : constant Real := L * 0.5 * Math.Sqrt (S / Ev);
            C      : constant Real := Math.Cos (Ux);
            Sn     : constant Real := Math.Sin (Ux);
            Gs     : constant Real := C + (Yv - S) * Sn * Ux / (2.0 * S) + Ec;
            Common : constant Real := (S - Yv) * Sn * Ux;
            N      : constant U.Note :=
              U.Positive_Note
                (Names,
                 [Yv, Ev, L, Ec],
                 [Yield_Stress.Std_Dev,
                  E.Std_Dev,
                  Slenderness.Std_Dev,
                  Ecc.Std_Dev]);
         begin
            if not (Gs > 0.0 and then H.Is_Finite (Gs)) then
               return U.Unavailable_Result (4, S, Slope_Reason);
            end if;
            return
              U.Finish
                (Names,
                 Us,
                 S,
                 [C / Gs, -Common / (2.0 * Ev) / Gs, Common / L / Gs, -S / Gs],
                 Corr,
                 N);
         end;
      end;
   end Secant_Yield_Stress;
   function Secant_Yield_Stress
     (Yield_Stress, E, Slenderness, Ecc : U.Measured) return U.Output
   is (Secant_Yield_Stress
         (Yield_Stress, E, Slenderness, Ecc, U.Identity (4)));

   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : U.Measured; Corr : U.Matrix)
      return U.Output
   is
      Names : constant String := "sigma,e,slenderness,ecc_a,ecc_b";
      Us    : constant U.Vector :=
        [Sigma.Std_Dev,
         E.Std_Dev,
         Slenderness.Std_Dev,
         Ecc_A.Std_Dev,
         Ecc_B.Std_Dev];
   begin
      U.Check_Std_Dev (Names, Us);
      declare
         F : constant Result :=
           Secant_Max_Stress_Unequal
             (Sigma.Value,
              E.Value,
              Slenderness.Value,
              Ecc_A.Value,
              Ecc_B.Value);
      begin
         if not F.Success then
            raise U.Invalid_Input with Display (F.Fault);
         end if;
         declare
            Sg                : constant Real := Sigma.Value;
            Ev                : constant Real := E.Value;
            L                 : constant Real := Slenderness.Value;
            A                 : constant Real := Ecc_A.Value;
            B                 : constant Real := Ecc_B.Value;
            Ux                : constant Real := L * 0.5 * Math.Sqrt (Sg / Ev);
            Beta              : constant Real :=
              (if B > 0.0 then A / B else 0.0);
            Amp, Amp_U, Amp_B : Real;
            N                 : U.Note;
         begin
            Amplification (Ux, Beta, Amp, Amp_U, Amp_B);
            N :=
              U.First
                (Sigma_Upper (Sg, Ev, L, Sigma.Std_Dev),
                 U.First
                   (U.Limit ("sigma", Sg, Sigma.Std_Dev, 0.0, True),
                    U.First
                      (U.Limit ("e", Ev, E.Std_Dev, 0.0, False),
                       U.First
                         (U.Limit
                            ("slenderness",
                             L,
                             Slenderness.Std_Dev,
                             0.0,
                             False),
                          Ends_Note (A, B, Ecc_A.Std_Dev, Ecc_B.Std_Dev)))));
            return
              U.Finish
                (Names,
                 Us,
                 F.Value,
                 [1.0 + B * Amp + 0.5 * B * Amp_U * Ux,
                  -0.5 * Sg * B * Amp_U * Ux / Ev,
                  Sg * B * Amp_U * Ux / L,
                  (if B > 0.0 then Sg * Amp_B else 0.0),
                  Sg * (Amp - Beta * Amp_B)],
                 Corr,
                 N);
         end;
      end;
   end Secant_Max_Stress_Unequal;
   function Secant_Max_Stress_Unequal
     (Sigma, E, Slenderness, Ecc_A, Ecc_B : U.Measured) return U.Output
   is (Secant_Max_Stress_Unequal
         (Sigma, E, Slenderness, Ecc_A, Ecc_B, U.Identity (5)));

   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : U.Measured; Corr : U.Matrix)
      return U.Output
   is
      Names : constant String := "yield_stress,e,slenderness,ecc_a,ecc_b";
      Us    : constant U.Vector :=
        [Yield_Stress.Std_Dev,
         E.Std_Dev,
         Slenderness.Std_Dev,
         Ecc_A.Std_Dev,
         Ecc_B.Std_Dev];

      function Name_Of (K : Standard.Positive) return String
      is (case K is
            when 1      => "yield_stress",
            when 2      => "e",
            when 3      => "slenderness",
            when 4      => "ecc_a",
            when others => "ecc_b");
   begin
      U.Check_Std_Dev (Names, Us);
      declare
         F : constant Result :=
           Secant_Yield_Stress_Unequal
             (Yield_Stress.Value,
              E.Value,
              Slenderness.Value,
              Ecc_A.Value,
              Ecc_B.Value);
      begin
         if not F.Success then
            raise U.Invalid_Input with Display (F.Fault);
         end if;
         declare
            Yv  : constant Real := Yield_Stress.Value;
            Ev  : constant Real := E.Value;
            L   : constant Real := Slenderness.Value;
            A   : constant Real := Ecc_A.Value;
            B   : constant Real := Ecc_B.Value;
            Pi2 : constant Real := H.Pi * H.Pi;
            N   : U.Note :=
              U.First
                (U.Limit ("yield_stress", Yv, Us (1), 0.0, False),
                 U.First
                   (U.Limit ("e", Ev, Us (2), 0.0, False),
                    U.First
                      (U.Limit ("slenderness", L, Us (3), 0.0, False),
                       Ends_Note (A, B, Us (4), Us (5)))));
         begin
            if B = 0.0 or else A + B = 0.0 then
               --  The plain call returns min (Euler stress, y / (1 + b)): a
               --  corner where they meet. The value is continuous there.
               declare
                  Va  : constant Real := Yv / (1.0 + B);
                  Vb  : constant Real := Pi2 * Ev / (L * L);
                  Ga  : constant U.Vector :=
                    [1.0 / (1.0 + B),
                     0.0,
                     0.0,
                     0.0,
                     -Yv / ((1.0 + B) * (1.0 + B))];
                  Gb  : constant U.Vector :=
                    [0.0, Pi2 / (L * L), -2.0 * Vb / L, 0.0, 0.0];
                  Gq  : constant U.Vector :=
                    [-Ga (1), Gb (2), Gb (3), 0.0, -Ga (5)];
                  Gap : constant Real := Vb - Va;
                  Sdq : constant Real := U.Combine (Gq, Us, Corr);
                  G   : U.Vector (1 .. 5) := (if Gap < 0.0 then Gb else Ga);
               begin
                  if Sdq > 0.0 and then abs Gap <= 2.0 * Sdq then
                     G :=
                       (if U.Combine (Gb, Us, Corr) > U.Combine (Ga, Us, Corr)
                        then Gb
                        else Ga);
                     declare
                        Top  : Real := 0.0;
                        Pick : Standard.Positive := 1;
                     begin
                        for K in 1 .. 5 loop
                           if abs (Gq (K) * Us (K)) > Top then
                              Top := abs (Gq (K) * Us (K));
                              Pick := K;
                           end if;
                        end loop;
                        N := U.Near_Limit_Note (Name_Of (Pick));
                     end;
                  end if;
                  return U.Finish (Names, Us, F.Value, G, Corr, N);
               end;
            end if;
            --  Implicit slope of the root s of
            --  g (s) = (s - y) F + s ecc_b H = 0.
            declare
               S                  : constant Real := F.Value;
               Ux                 : constant Real :=
                 L * 0.5 * Math.Sqrt (S / Ev);
               Beta               : constant Real := A / B;
               C                  : constant Real := Math.Cos (Ux);
               Sn                 : constant Real := Math.Sin (Ux);
               Cc                 : constant Real := C * C - Sn * Sn;
               Ff, Fu, Hh, Hu, Hb : Real;
            begin
               if Beta > Cc then
                  Hh := Hypot ((1.0 + Beta) * Sn, (1.0 - Beta) * C);
                  Ff := 2.0 * Sn * C;
                  Fu := 2.0 * Cc;
                  Hu := 2.0 * Beta * Ff / Hh;
                  Hb := (Beta - Cc) / Hh;
               else
                  Ff := 1.0;
                  Fu := 0.0;
                  Hh := 1.0;
                  Hu := 0.0;
                  Hb := 0.0;
               end if;
               declare
                  Us2     : constant Real := Ux / (2.0 * S);
                  Bracket : constant Real := (S - Yv) * Fu + S * B * Hu;
                  Gs      : constant Real :=
                    Ff + (S - Yv) * Fu * Us2 + B * Hh + S * B * Hu * Us2;
               begin
                  if not (Gs > 0.0 and then H.Is_Finite (Gs)) then
                     return U.Unavailable_Result (5, S, Slope_Reason);
                  end if;
                  return
                    U.Finish
                      (Names,
                       Us,
                       S,
                       [Ff / Gs,
                        Bracket * Ux / (2.0 * Ev) / Gs,
                        -Bracket * Ux / L / Gs,
                        -S * Hb / Gs,
                        -S * (Hh - Beta * Hb) / Gs],
                       Corr,
                       N);
               end;
            end;
         end;
      end;
   end Secant_Yield_Stress_Unequal;
   function Secant_Yield_Stress_Unequal
     (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B : U.Measured) return U.Output
   is (Secant_Yield_Stress_Unequal
         (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B, U.Identity (5)));
end Ricemath_Stability.Secant;
