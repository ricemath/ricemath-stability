with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Euler
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   use type U.Note_Kind;
   function Propagate
     (Names  : String;
      Xs, Us : U.Vector;
      Plain  : Result;
      G      : U.Vector;
      Corr   : U.Matrix) return U.Output;
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Vector is array (Positive range <>) of Real;
   function Inputs
     (Values : Vector; Names : String; Last_Nonnegative : Boolean := False)
      return Result;
   function Bisect
     (F : not null access function (X : Real) return Real; Hi : Real)
      return Result;
   function Finite
     (Value : Real; Waves : Real := 1.0; Length : Positive := 1) return Result
   is (if H.Is_Finite (Value)
       then (True, Value, Waves, Length)
       else (False, Not_Finite_Error));
   --  Names and values follow Rust argument order, before arithmetic.
   function Inputs
     (Values : Vector; Names : String; Last_Nonnegative : Boolean := False)
      return Result
   is
      First : Positive := Names'First;
      Last  : Natural;
   begin
      for I in Values'Range loop
         Last := First;
         while Last <= Names'Last and then Names (Last) /= ',' loop
            Last := Last + 1;
         end loop;
         if not H.Is_Finite (Values (I)) then
            return
              (False, Invalid (Names (First .. Last - 1), "must be finite"));
         elsif Values (I) < 0.0
           or else (Values (I) = 0.0
                    and then not (Last_Nonnegative and then I = Values'Last))
         then
            return
              (False,
               Invalid
                 (Names (First .. Last - 1),
                  (if Last_Nonnegative and then I = Values'Last
                   then "must be finite and not negative"
                   else "must be finite and greater than 0")));
         end if;
         First := Last + 1;
      end loop;
      return Finite (0.0);
   end Inputs;
   function Euler_Load (E, I, L_Eff : Real) return Result is
      Checked : constant Result := Inputs ([E, I, L_Eff], "e,i,l_eff");
      Q       : Real;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Q := H.Pi / L_Eff;
      return Finite (Q * Q * E * I);
   end Euler_Load;
   function Euler_Stress (E, Slenderness : Real) return Result is
      Checked : constant Result := Inputs ([E, Slenderness], "e,slenderness");
      Q       : Real;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Q := H.Pi / Slenderness;
      return Finite (Q * Q * E);
   end Euler_Stress;
   function Euler_Slenderness (E, Stress : Real) return Result is
      Checked : constant Result := Inputs ([E, Stress], "e,stress");
   begin
      if not Checked.Success then
         return Checked;
      end if;
      return Finite (H.Pi * (Math.Sqrt (E) / Math.Sqrt (Stress)));
   end Euler_Slenderness;
   function Euler_Load_Foundation (E, I, L, K_F : Real) return Result is
      Checked                                  : constant Result :=
        Inputs ([E, I, L, K_F], "e,i,l,k_f", Last_Nonnegative => True);
      Q, Base, Root_EI, M_Star, M0, M1, P0, P1 : Real;
   begin
      if not Checked.Success then
         return Checked;
      end if;
      Q := H.Pi / L;
      Base := Q * Q * E * I;
      if K_F = 0.0 then
         return Finite (Base, 1.0, 2);
      else
         Root_EI := Math.Sqrt (E) * Math.Sqrt (I);
         M_Star := (L / H.Pi) * Math.Sqrt (Math.Sqrt (K_F) / Root_EI);
         M0 := H.Max (Real'Floor (M_Star), 1.0);
         M1 := M0 + 1.0;
         P0 := Base * M0 * M0 + K_F * L * L / (M0 * M0 * H.Pi * H.Pi);
         P1 := Base * M1 * M1 + K_F * L * L / (M1 * M1 * H.Pi * H.Pi);
         if P1 < P0 then
            P0 := P1;
            M0 := M1;
         end if;
         return Finite (P0, M0, 2);
      end if;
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
         return (False, Not_Converged_Error (0));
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
              (False, Not_Converged_Error (Interfaces.Unsigned_32 (Step)));
         end if;
      end loop;
      return (False, Not_Converged_Error (2200));
   end Bisect;
   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : Real) return Result
   is
      Checked       : Result :=
        Inputs ([E, I1, L1, N1, I2, L2, N2], "e,i1,l1,n1,i2,l2,n2");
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
   --  Shared path of the uncertain calls. Names are the input names, Xs the
   --  nominal values, Us the deviations, Plain the plain result and G the
   --  gradient from the nominal values.
   function Propagate
     (Names  : String;
      Xs, Us : U.Vector;
      Plain  : Result;
      G      : U.Vector;
      Corr   : U.Matrix) return U.Output
   is
      Note  : U.Note;
      First : Positive := Names'First;
      Last  : Natural;
   begin
      U.Check_Std_Dev (Names, Us);
      if not Plain.Success then
         raise U.Invalid_Input with Display (Plain.Fault);
      end if;
      for K in Xs'Range loop
         Last := First;
         while Last <= Names'Last and then Names (Last) /= ',' loop
            Last := Last + 1;
         end loop;
         --  Every input of this module has the range value > 0.
         if Note.Kind = U.None and then Xs (K) - 2.0 * Us (K) <= 0.0 then
            Note := U.Near_Limit_Note (Names (First .. Last - 1));
         end if;
         First := Last + 1;
      end loop;
      return
        (Count    => G'Length,
         Plain    => Plain.Value,
         Std_Dev  => U.Combine (G, Us, Corr),
         Gradient => G,
         Note     => Note);
   end Propagate;
   function Euler_Load
     (E, I, L_Eff : U.Measured; Corr : U.Matrix) return U.Output
   is
      F : constant Result := Euler_Load (E.Value, I.Value, L_Eff.Value);
   begin
      if not F.Success then
         return Propagate ("e,i,l_eff", [1.0], [1.0], F, [1.0], Corr);
      end if;
      return
        Propagate
          ("e,i,l_eff",
           [E.Value, I.Value, L_Eff.Value],
           [E.Std_Dev, I.Std_Dev, L_Eff.Std_Dev],
           F,
           [F.Value / E.Value,
            F.Value / I.Value,
            -2.0 * F.Value / L_Eff.Value],
           Corr);
   end Euler_Load;
   function Euler_Load (E, I, L_Eff : U.Measured) return U.Output
   is (Euler_Load (E, I, L_Eff, U.Identity (3)));
   function Euler_Stress
     (E, Slenderness : U.Measured; Corr : U.Matrix) return U.Output
   is
      F : constant Result := Euler_Stress (E.Value, Slenderness.Value);
   begin
      if not F.Success then
         return Propagate ("e,slenderness", [1.0], [1.0], F, [1.0], Corr);
      end if;
      return
        Propagate
          ("e,slenderness",
           [E.Value, Slenderness.Value],
           [E.Std_Dev, Slenderness.Std_Dev],
           F,
           [F.Value / E.Value, -2.0 * F.Value / Slenderness.Value],
           Corr);
   end Euler_Stress;
   function Euler_Stress (E, Slenderness : U.Measured) return U.Output
   is (Euler_Stress (E, Slenderness, U.Identity (2)));
   function Euler_Slenderness
     (E, Stress : U.Measured; Corr : U.Matrix) return U.Output
   is
      F : constant Result := Euler_Slenderness (E.Value, Stress.Value);
   begin
      if not F.Success then
         return Propagate ("e,stress", [1.0], [1.0], F, [1.0], Corr);
      end if;
      return
        Propagate
          ("e,stress",
           [E.Value, Stress.Value],
           [E.Std_Dev, Stress.Std_Dev],
           F,
           [F.Value / (2.0 * E.Value), -F.Value / (2.0 * Stress.Value)],
           Corr);
   end Euler_Slenderness;
   function Euler_Slenderness (E, Stress : U.Measured) return U.Output
   is (Euler_Slenderness (E, Stress, U.Identity (2)));
   function Euler_Load_Foundation
     (E, I, L, K_F : U.Measured; Corr : U.Matrix) return Foundation_Output
   is
      Names : constant String := "e,i,l,k_f";
      Us    : constant U.Vector :=
        [E.Std_Dev, I.Std_Dev, L.Std_Dev, K_F.Std_Dev];
      Xs    : constant U.Vector := [E.Value, I.Value, L.Value, K_F.Value];
      Pi2   : constant Real := H.Pi * H.Pi;
      Zero4 : constant U.Vector := [0.0, 0.0, 0.0, 0.0];

      function Boundary_Index (Z : Real) return Real
      is ((Math.Sqrt (1.0 + 4.0 * Math.Sqrt (Real'Max (Z, 0.0))) - 1.0) * 0.5);

      function Gradient_At (M : Real) return U.Vector;
      function Gradient_At (M : Real) return U.Vector is
         Q2      : constant Real := Pi2 * M * M / (L.Value * L.Value);
         Base    : constant Real := Q2 * E.Value * I.Value;
         Support : constant Real := K_F.Value / Q2;
      begin
         return
           [Q2 * I.Value,
            Q2 * E.Value,
            2.0 * (Support - Base) / L.Value,
            1.0 / Q2];
      end Gradient_At;
   begin
      U.Check_Std_Dev (Names, Us);
      declare
         F : constant Result :=
           Euler_Load_Foundation (E.Value, I.Value, L.Value, K_F.Value);
      begin
         if not F.Success then
            raise U.Invalid_Input with Display (F.Fault);
         end if;
         declare
            Scale  : constant Real :=
              (L.Value * L.Value / Pi2)
              * (L.Value * L.Value / Pi2)
              / (E.Value * I.Value);
            Z      : constant Real := K_F.Value * Scale;
            Dz     : constant U.Vector :=
              [-Z / E.Value, -Z / I.Value, 4.0 * Z / L.Value, Scale];
            Uz_C   : constant Real := U.Combine (Dz, Us, Corr);
            Radius : constant Real :=
              2.0 * Uz_C + 16.0 * Real'Model_Epsilon * Z;
            Lower  : constant Real := Boundary_Index (Z - Radius);
            Upper  : constant Real := Boundary_Index (Z + Radius);
            Low    : constant Real :=
              (if Lower <= Real'Floor (Lower)
               then Real'Max (Lower, 1.0)
               else Real'Floor (Lower) + 1.0);
            High   : constant Real := Real'Max (Real'Floor (Upper) + 1.0, 1.0);
            Note   : constant U.Note := U.Positive_Note (Names, Xs, Us);
            Cross  : constant Boolean := Low < High;
            Grad   : U.Vector := Gradient_At (F.Waves);
         begin
            if Cross then
               if (for all Sd of Us => Sd = 0.0) then
                  declare
                     Reason : constant String :=
                       "k_f mode crossing has no unique load gradient";
                  begin
                     return
                       (Load => U.Unavailable_Result (4, F.Value, Reason),
                        Mode => U.Unavailable_Result (4, F.Waves, Reason));
                  end;
               end if;
               declare
                  Left  : constant U.Vector := Gradient_At (Low);
                  Right : constant U.Vector := Gradient_At (High);
               begin
                  Grad :=
                    (if U.Combine (Left, Us, Corr)
                       >= U.Combine (Right, Us, Corr)
                     then Left
                     else Right);
               end;
               return
                 (Load =>
                    U.Finish
                      (Names,
                       Us,
                       F.Value,
                       Grad,
                       Corr,
                       U.Near_Limit_Note ("k_f mode crossing")),
                  Mode =>
                    U.Unavailable_Result
                      (4,
                       F.Waves,
                       "k_f mode crossing has a discontinuous half-wave"
                       & " number"));
            end if;
            return
              (Load => U.Finish (Names, Us, F.Value, Grad, Corr, Note),
               Mode => U.Finish (Names, Us, F.Waves, Zero4, Corr, Note));
         end;
      end;
   end Euler_Load_Foundation;

   function Euler_Load_Foundation
     (E, I, L, K_F : U.Measured) return Foundation_Output
   is (Euler_Load_Foundation (E, I, L, K_F, U.Identity (4)));

   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names : constant String := "e,i1,l1,n1,i2,l2,n2";
      Xs    : constant U.Vector :=
        [E.Value, I1.Value, L1.Value, N1.Value, I2.Value, L2.Value, N2.Value];
      Us    : constant U.Vector :=
        [E.Std_Dev,
         I1.Std_Dev,
         L1.Std_Dev,
         N1.Std_Dev,
         I2.Std_Dev,
         L2.Std_Dev,
         N2.Std_Dev];
      F     : constant Result :=
        Stepped_Column_Factor
          (E.Value,
           I1.Value,
           L1.Value,
           N1.Value,
           I2.Value,
           L2.Value,
           N2.Value);
   begin
      if not F.Success then
         return Propagate (Names, [1.0], [1.0], F, [1.0], Corr);
      end if;
      declare
         Y     : constant Real := F.Value;
         A     : constant Real :=
           Math.Sqrt (Y * N1.Value / (E.Value * I1.Value)) * L1.Value;
         B     : constant Real :=
           Math.Sqrt (Y * N2.Value / (E.Value * I2.Value)) * L2.Value;
         Wa    : constant Real := A / (Math.Sin (A) * Math.Cos (A));
         Wb    : constant Real := B / (Math.Sin (B) * Math.Cos (B));
         Scale : constant Real := -Y / (Wa + Wb);
      begin
         return
           Propagate
             (Names,
              Xs,
              Us,
              F,
              [Scale * (-(Wa + Wb) / E.Value),
               Scale * (-(Wa + 1.0) / I1.Value),
               Scale * 2.0 * Wa / L1.Value,
               Scale * (Wa - 1.0) / N1.Value,
               Scale * (1.0 - Wb) / I2.Value,
               Scale * 2.0 * Wb / L2.Value,
               Scale * (Wb + 1.0) / N2.Value],
              Corr);
      end;
   end Stepped_Column_Factor;

   function Stepped_Column_Factor
     (E, I1, L1, N1, I2, L2, N2 : U.Measured) return U.Output
   is (Stepped_Column_Factor (E, I1, L1, N1, I2, L2, N2, U.Identity (7)));
end Ricemath_Stability.Euler;
