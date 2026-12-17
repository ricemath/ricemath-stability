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
end Ricemath_Stability.Beamcolumn;
