with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Euler
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Vector is array (Positive range <>) of Real;

   function Finite (Value : Real) return Result;
   function Check
     (Name : String; Value : Real; Nonnegative : Boolean := False)
      return Result;
   function Positive_Inputs (Values : Vector; Names : String) return Result;
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result;

   function Finite (Value : Real) return Result is
   begin
      if H.Is_Finite (Value) then
         return (Success => True, Value => Value, others => <>);
      end if;
      return (Success => False, Fault => Not_Finite_Error);
   end Finite;

   function Check
     (Name : String; Value : Real; Nonnegative : Boolean := False)
      return Result is
   begin
      if not H.Is_Finite (Value) then
         return (Success => False, Fault => Invalid (Name, "must be finite"));
      elsif Value > 0.0 or else (Nonnegative and then Value = 0.0) then
         return Finite (0.0);
      elsif Nonnegative then
         return
           (Success => False,
            Fault   => Invalid (Name, "must be finite and not negative"));
      end if;
      return
        (Success => False,
         Fault   => Invalid (Name, "must be finite and greater than 0"));
   end Check;

   --  Names follow the Rust argument order. Check before any arithmetic.
   function Positive_Inputs (Values : Vector; Names : String) return Result is
      First   : Positive := Names'First;
      Last    : Natural;
      Checked : Result;
   begin
      for Value of Values loop
         Last := First;
         while Last <= Names'Last and then Names (Last) /= ',' loop
            Last := Last + 1;
         end loop;
         Checked := Check (Names (First .. Last - 1), Value);
         if not Checked.Success then
            return Checked;
         end if;
         First := Last + 1;
      end loop;
      return Finite (0.0);
   end Positive_Inputs;

   function Euler_Load (E, I, L_Eff : Real) return Result is
      Checked : constant Result :=
        Positive_Inputs ([E, I, L_Eff], "e,i,l_eff");
      Q       : Real;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Q := H.Pi / L_Eff;
      return Finite (Q * Q * E * I);
   end Euler_Load;

   function Euler_Stress (E, Slenderness : Real) return Result is
      Checked : constant Result :=
        Positive_Inputs ([E, Slenderness], "e,slenderness");
      Q       : Real;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Q := H.Pi / Slenderness;
      return Finite (Q * Q * E);
   end Euler_Stress;

   function Euler_Slenderness (E, Stress : Real) return Result is
      Checked : constant Result := Positive_Inputs ([E, Stress], "e,stress");
   begin
      if not Checked.Success then
         return Checked;
      end if;
      return Finite (H.Pi * (Math.Sqrt (E) / Math.Sqrt (Stress)));
   end Euler_Slenderness;

   function Euler_Load_Foundation (E, I, L, K_F : Real) return Result is
      Checked                                  : Result :=
        Positive_Inputs ([E, I, L], "e,i,l");
      Q, Base, Root_EI, M_Star, M0, M1, P0, P1 : Real;
      Selected                                 : Result;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Checked := Check ("k_f", K_F, Nonnegative => True);
      if not Checked.Success then
         return Checked;
      end if;
      Q := H.Pi / L;
      Base := Q * Q * E * I;
      if K_F = 0.0 then
         Selected := Finite (Base);
      else
         Root_EI := Math.Sqrt (E) * Math.Sqrt (I);
         M_Star := (L / H.Pi) * Math.Sqrt (Math.Sqrt (K_F) / Root_EI);
         M0 := H.Max (Real'Floor (M_Star), 1.0);
         M1 := M0 + 1.0;
         P0 := Base * M0 * M0 + K_F * L * L / (M0 * M0 * H.Pi * H.Pi);
         P1 := Base * M1 * M1 + K_F * L * L / (M1 * M1 * H.Pi * H.Pi);
         if P1 < P0 then
            Selected := Finite (P1);
            M0 := M1;
         else
            Selected := Finite (P0);
         end if;
         if Selected.Success then
            Selected.Waves := M0;
         end if;
      end if;
      if Selected.Success then
         Selected.Length := 2;
      end if;
      return Selected;
   end Euler_Load_Foundation;

   --  Rust bisection keeps the endpoint with smaller residual at adjacency.
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result
   is
      A     : Real := 0.0;
      B     : Real := Hi;
      FA    : Real := F (A);
      FB    : Real := F (B);
      M, FM : Real;
   begin
      if FA = 0.0 then
         return Finite (A);
      elsif FB = 0.0 then
         return Finite (B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (Success => False, Fault => Not_Converged_Error (0));
      end if;
      for Step in 0 .. 2199 loop
         M := A + (B - A) * 0.5;
         if M <= A or else M >= B then
            return Finite ((if abs FA <= abs FB then A else B));
         end if;
         FM := F (M);
         if FM < 0.0 then
            A := M;
            FA := FM;
         elsif FM > 0.0 then
            B := M;
            FB := FM;
         elsif FM = 0.0 then
            return Finite (M);
         else
            return
              (Success => False,
               Fault   => Not_Converged_Error (Interfaces.Unsigned_32 (Step)));
         end if;
      end loop;
      return (Success => False, Fault => Not_Converged_Error (2200));
   end Bisect;

   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : Real) return Result
   is
      Checked       : Result :=
        Positive_Inputs ([E, I1, L1, N1, I2, L2, N2], "e,i1,l1,n1,i2,l2,n2");
      Q1, Q2, Hi, R : Real;
      function Residual (Value : Real) return Real;
      function Residual (Value : Real) return Real is
         A : constant Real := Math.Sqrt (Value * N1 / (E * I1)) * L1;
         B : constant Real := Math.Sqrt (Value * N2 / (E * I2)) * L2;
      begin
         return
           N2
           * R
           * Math.Sin (A)
           * Math.Sin (B)
           - N1 * Math.Cos (A) * Math.Cos (B);
      end Residual;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Q1 := H.Frac_Pi_2 / L1;
      Q2 := H.Frac_Pi_2 / L2;
      Hi := H.Min (Q1 * Q1 * E * I1 / N1, Q2 * Q2 * E * I2 / N2);
      Checked := Finite (Hi);
      if not Checked.Success then
         return Checked;
      end if;
      R := Math.Sqrt ((N1 * I2) / (N2 * I1));
      Checked := Finite (R);
      if not Checked.Success then
         return Checked;
      end if;
      return Bisect (Residual'Access, Hi);
   end Stepped_Column_Factor;
end Ricemath_Stability.Euler;
