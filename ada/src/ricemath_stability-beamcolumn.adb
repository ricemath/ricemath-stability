with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Beamcolumn
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use Math;

   function Finite (V : Real) return Result
   is (if H.Is_Finite (V) then (True, V) else (False, Not_Finite_Error));

   function Bad (Name, Reason : String) return Result
   is (False, Invalid (Name, Reason));

   --  The first fault of a nonnegative finite p below Limit, else Success.
   function Check_P (P, Limit : Real; Text : String) return Result
   is (if not H.Is_Finite (P)
       then Bad ("p", "must be finite")
       elsif not (P >= 0.0)
       then Bad ("p", "must be finite and not negative")
       elsif P >= Limit
       then Bad ("p", Text)
       else (True, 0.0));

   function Half_Turn (P : Real) return Real
   is (H.Frac_Pi_2 * Sqrt (P));

   function Pinned (P : Real) return Result
   is (Check_P (P, 1.0, "must be less than 1"));

   function Fixed (P : Real) return Result
   is (Check_P (P, 4.0, "must be less than 4"));

   function Amplification_Uniform_Load (P : Real) return Result is
      C : constant Result := Pinned (P);
   begin
      if not C.Success then
         return C;
      end if;
      declare
         U : constant Real := Half_Turn (P);
         W : constant Real := U * 0.5;
         S : constant Real := (if W > 0.0 then Sin (W) / W else 1.0);
      begin
         return Finite (S * S / Cos (U));
      end;
   end Amplification_Uniform_Load;

   function Amplification_Point_Load (P : Real) return Result is
      C : constant Result := Pinned (P);
   begin
      if not C.Success then
         return C;
      end if;
      declare
         U : constant Real := Half_Turn (P);
      begin
         return Finite (if U > 0.0 then Tan (U) / U else 1.0);
      end;
   end Amplification_Point_Load;

   function Amplification_End_Moments (P, Beta : Real) return Result is
      C : constant Result := Pinned (P);
   begin
      if not C.Success then
         return C;
      elsif not H.Is_Finite (Beta) then
         return Bad ("beta", "must be finite");
      elsif Beta < -1.0 or else Beta > 1.0 then
         return Bad ("beta", "must be in [-1, 1]");
      end if;
      declare
         U     : constant Real := Half_Turn (P);
         Value : Real := 1.0;
      begin
         if Beta > Cos (2.0 * U) then
            declare
               Sn : constant Real := Sin (U);
               D  : constant Real := 1.0 - Beta;
            begin
               Value :=
                 Sqrt (D * D + 4.0 * Beta * (Sn * Sn)) / (2.0 * Sn * Cos (U));
            end;
         end if;
         return Finite (Value);
      end;
   end Amplification_End_Moments;

   function Amplification_Fixed_Point_Load (P : Real) return Result is
      C : constant Result := Fixed (P);
   begin
      if not C.Success then
         return C;
      end if;
      declare
         W : constant Real := Half_Turn (P) * 0.5;
      begin
         return Finite (if W > 0.0 then Tan (W) / W else 1.0);
      end;
   end Amplification_Fixed_Point_Load;

   function Fixed_Uniform (P : Real; Mid : Boolean) return Result;
   function Fixed_Uniform (P : Real; Mid : Boolean) return Result is
      C                                    : constant Result := Fixed (P);
      Factor                               : constant Real :=
        (if Mid then 6.0 else 3.0);
      U, Z, Term, Sum, Next, Sn, Numerator : Real;
   begin
      if not C.Success then
         return C;
      elsif P = 0.0 then
         return (True, 1.0);
      end if;
      U := Half_Turn (P);
      if U <= 1.0 then
         --  Divide the series by u^3 first to keep tiny inputs exact.
         Z := U * U;
         Term := 1.0 / Factor;
         Sum := Term;
         for N in 1 .. 16 loop
            Term := (-Term) * Z / Real ((2 * N + 2) * (2 * N + 3));
            if not Mid then
               Term := Term * Real (N + 1) / Real (N);
            end if;
            Next := Sum + Term;
            exit when Next = Sum;
            Sum := Next;
         end loop;
         return Finite (Factor * Sum / (Sin (U) / U));
      end if;
      Sn := Sin (U);
      Numerator := (if Mid then U - Sn else Sn - U * Cos (U));
      return Finite (Factor * Numerator / (U * U * Sn));
   end Fixed_Uniform;

   function Amplification_Fixed_Uniform_End (P : Real) return Result
   is (Fixed_Uniform (P, False));

   function Amplification_Fixed_Uniform_Mid (P : Real) return Result
   is (Fixed_Uniform (P, True));

   --  Series for u <= 1, else the closed form. Uniform picks the load shape.
   function Deflection_Ratio (U : Real; Uniform : Boolean) return Result;
   function Deflection_Ratio (U : Real; Uniform : Boolean) return Result is
      Z    : constant Real := U * U;
      Term : Real := 1.0;
      Sum  : Real := 1.0;
      Next : Real;
   begin
      if U <= 1.0 then
         for N in 1 .. 16 loop
            declare
               M   : constant Long_Long_Integer :=
                 Long_Long_Integer (2 * N + 2);
               B   : constant Long_Long_Integer := (M + 2) * (M + 1);
               Num : constant Long_Long_Integer :=
                 (if Uniform then B - 2 else Long_Long_Integer (N + 1));
               Den : constant Long_Long_Integer :=
                 (if Uniform
                  then (M * (M - 1) - 2) * B
                  else Long_Long_Integer (N * (2 * N + 2) * (2 * N + 3)));
            begin
               Term := (-Term) * Z * Real (Num) / Real (Den);
            end;
            Next := Sum + Term;
            exit when Next = Sum;
            Sum := Next;
         end loop;
         return Finite (Sum / Cos (U));
      elsif Uniform then
         return
           Finite (24.0 * (1.0 / Cos (U) - 1.0 - Z * 0.5) / (5.0 * Z * Z));
      end if;
      return Finite (3.0 * (Tan (U) - U) / (U * Z));
   end Deflection_Ratio;

   function Deflection_Amplification_Uniform_Load (P : Real) return Result is
      C : constant Result := Pinned (P);
   begin
      return (if C.Success then Deflection_Ratio (Half_Turn (P), True) else C);
   end Deflection_Amplification_Uniform_Load;

   function Deflection_Amplification_Point_Load (P : Real) return Result is
      C : constant Result := Pinned (P);
   begin
      return
        (if C.Success then Deflection_Ratio (Half_Turn (P), False) else C);
   end Deflection_Amplification_Point_Load;

   function Deflection_Amplification_Fixed_Uniform_Load
     (P : Real) return Result
   is
      C : constant Result := Fixed (P);
   begin
      return
        (if C.Success
         then Deflection_Ratio (Half_Turn (P) * 0.5, False)
         else C);
   end Deflection_Amplification_Fixed_Uniform_Load;

   function Deflection_Amplification_Fixed_Point_Load (P : Real) return Result
   is (Deflection_Amplification_Fixed_Uniform_Load (P));

   --  Uncertain calls. Slope is d(value)/dP: closed form in u = pi/2 sqrt(P)
   --  for u >= 0.1; a five-point forward difference of the plain call below,
   --  where the closed forms cancel.
   type Kind is
     (Uniform,
      Point,
      Fixed_End,
      Fixed_Mid,
      Fixed_Point,
      D_Uniform,
      D_Point,
      D_Fixed_Uniform,
      D_Fixed_Point);

   function Plain_Of (K : Kind; P : Real) return Real;
   function Plain_Of (K : Kind; P : Real) return Real is
      R : constant Result :=
        (case K is
           when Uniform         => Amplification_Uniform_Load (P),
           when Point           => Amplification_Point_Load (P),
           when Fixed_End       => Amplification_Fixed_Uniform_End (P),
           when Fixed_Mid       => Amplification_Fixed_Uniform_Mid (P),
           when Fixed_Point     => Amplification_Fixed_Point_Load (P),
           when D_Uniform       => Deflection_Amplification_Uniform_Load (P),
           when D_Point         => Deflection_Amplification_Point_Load (P),
           when D_Fixed_Uniform =>
             Deflection_Amplification_Fixed_Uniform_Load (P),
           when D_Fixed_Point   =>
             Deflection_Amplification_Fixed_Point_Load (P));
   begin
      return (if R.Success then R.Value else 0.0);
   end Plain_Of;

   function Slope (K : Kind; P : Real) return Real;
   function Slope (K : Kind; P : Real) return Real is
      Du   : constant Real := Half_Turn (P);
      --  Half-angle kinds use w = u / 2.
      Half : constant Boolean :=
        K in Fixed_Point | D_Fixed_Uniform | D_Fixed_Point;
      A    : constant Real := (if Half then Du * 0.5 else Du);
      Sn   : constant Real := Sin (A);
      Cs   : constant Real := Cos (A);
      Tn   : constant Real := Tan (A);
      Sec  : constant Real := 1.0 / Cs;
      Dfda : Real;
   begin
      if Du < 0.1 then
         declare
            Hs : constant Real := 0.005;
            F  : array (0 .. 4) of Real;
         begin
            for I in F'Range loop
               F (I) := Plain_Of (K, P + Real (I) * Hs);
            end loop;
            return
              (-25.0 * F (0)
               + 48.0 * F (1)
               - 36.0 * F (2)
               + 16.0 * F (3)
               - 3.0 * F (4))
              / (12.0 * Hs);
         end;
      end if;
      case K is
         when Uniform                                   =>
            Dfda := 2.0 * Sec * Tn / (A * A) - 4.0 * (Sec - 1.0) / (A * A * A);

         when Point | Fixed_Point                       =>
            Dfda := Sec * Sec / A - Tn / (A * A);

         when Fixed_End                                 =>
            Dfda :=
              3.0
              * ((A * Sn)
                 / (A * A * Sn)
                 - (Sn - A * Cs)
                   * (2.0 * A * Sn + A * A * Cs)
                   / ((A * A * Sn) * (A * A * Sn)));

         when Fixed_Mid                                 =>
            Dfda :=
              6.0
              * ((1.0 - Cs)
                 / (A * A * Sn)
                 - (A - Sn)
                   * (2.0 * A * Sn + A * A * Cs)
                   / ((A * A * Sn) * (A * A * Sn)));

         when D_Uniform                                 =>
            Dfda :=
              24.0
              / 5.0
              * ((Sec * Tn - A)
                 / (A**4)
                 - 4.0 * (Sec - 1.0 - A * A * 0.5) / (A**5));

         when D_Point | D_Fixed_Uniform | D_Fixed_Point =>
            Dfda := 3.0 * (Tn * Tn / A**3 - 3.0 * (Tn - A) / A**4);
      end case;
      --  dA/dP = A / (2 P) for both argument forms.
      return Dfda * A / (2.0 * P);
   end Slope;

   function Run
     (K : Kind; P : U.Measured; Limit : Real; Corr : U.Matrix) return U.Output;
   function Run
     (K : Kind; P : U.Measured; Limit : Real; Corr : U.Matrix) return U.Output
   is
      Note  : U.Note;
      Check : constant Result :=
        (if Limit > 1.0 then Fixed (P.Value) else Pinned (P.Value));
   begin
      U.Check_Std_Dev ("p", [P.Std_Dev]);
      if not Check.Success then
         raise U.Invalid_Input with Display (Check.Fault);
      end if;
      declare
         R : constant Result :=
           (case K is
              when Uniform         => Amplification_Uniform_Load (P.Value),
              when Point           => Amplification_Point_Load (P.Value),
              when Fixed_End       =>
                Amplification_Fixed_Uniform_End (P.Value),
              when Fixed_Mid       =>
                Amplification_Fixed_Uniform_Mid (P.Value),
              when Fixed_Point     => Amplification_Fixed_Point_Load (P.Value),
              when D_Uniform       =>
                Deflection_Amplification_Uniform_Load (P.Value),
              when D_Point         =>
                Deflection_Amplification_Point_Load (P.Value),
              when D_Fixed_Uniform =>
                Deflection_Amplification_Fixed_Uniform_Load (P.Value),
              when D_Fixed_Point   =>
                Deflection_Amplification_Fixed_Point_Load (P.Value));
         G : constant Real :=
           (if P.Value > 0.0 then Slope (K, P.Value) else Slope (K, 0.0));
      begin
         if not R.Success then
            raise U.Invalid_Input with Display (R.Fault);
         end if;
         if P.Std_Dev > 0.0
           and then (P.Value - 2.0 * P.Std_Dev < 0.0
                     or else P.Value + 2.0 * P.Std_Dev >= Limit)
         then
            Note := U.Near_Limit_Note ("p");
         end if;
         if not H.Is_Finite (G) then
            raise U.Invalid_Input with "p: derivative is not finite";
         end if;
         return
           (Count    => 1,
            Plain    => R.Value,
            Std_Dev  => U.Combine ([G], [P.Std_Dev], Corr),
            Gradient => [G],
            Note     => Note);
      end;
   end Run;
   function Amplification_Uniform_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (Uniform, P, 1.0, Corr));
   function Amplification_Uniform_Load (P : U.Measured) return U.Output
   is (Run (Uniform, P, 1.0, U.Identity (1)));
   function Amplification_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (Point, P, 1.0, Corr));
   function Amplification_Point_Load (P : U.Measured) return U.Output
   is (Run (Point, P, 1.0, U.Identity (1)));
   function Amplification_Fixed_Uniform_End
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (Fixed_End, P, 4.0, Corr));
   function Amplification_Fixed_Uniform_End (P : U.Measured) return U.Output
   is (Run (Fixed_End, P, 4.0, U.Identity (1)));
   function Amplification_Fixed_Uniform_Mid
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (Fixed_Mid, P, 4.0, Corr));
   function Amplification_Fixed_Uniform_Mid (P : U.Measured) return U.Output
   is (Run (Fixed_Mid, P, 4.0, U.Identity (1)));
   function Amplification_Fixed_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (Fixed_Point, P, 4.0, Corr));
   function Amplification_Fixed_Point_Load (P : U.Measured) return U.Output
   is (Run (Fixed_Point, P, 4.0, U.Identity (1)));
   function Deflection_Amplification_Uniform_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (D_Uniform, P, 1.0, Corr));
   function Deflection_Amplification_Uniform_Load
     (P : U.Measured) return U.Output
   is (Run (D_Uniform, P, 1.0, U.Identity (1)));
   function Deflection_Amplification_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (D_Point, P, 1.0, Corr));
   function Deflection_Amplification_Point_Load
     (P : U.Measured) return U.Output
   is (Run (D_Point, P, 1.0, U.Identity (1)));
   function Deflection_Amplification_Fixed_Uniform_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (D_Fixed_Uniform, P, 4.0, Corr));
   function Deflection_Amplification_Fixed_Uniform_Load
     (P : U.Measured) return U.Output
   is (Run (D_Fixed_Uniform, P, 4.0, U.Identity (1)));
   function Deflection_Amplification_Fixed_Point_Load
     (P : U.Measured; Corr : U.Matrix) return U.Output
   is (Run (D_Fixed_Point, P, 4.0, Corr));
   function Deflection_Amplification_Fixed_Point_Load
     (P : U.Measured) return U.Output
   is (Run (D_Fixed_Point, P, 4.0, U.Identity (1)));
end Ricemath_Stability.Beamcolumn;
