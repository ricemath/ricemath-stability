with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Solve;

package body Ricemath_Stability.Torsional
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package S is new Ricemath_Stability.Solve (Real);

   type Mode is (Positive_Only, Not_Negative, Any_Finite);

   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   --  Rust check_positive, check_nonnegative and check_finite.
   function Check (Name : String; Value : Real; M : Mode) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif M = Positive_Only and then Value <= 0.0
       then (False, Invalid (Name, "must be finite and greater than 0"))
       elsif M = Not_Negative and then Value < 0.0
       then (False, Invalid (Name, "must be finite and not negative"))
       else (True, Value));

   function Torsional_Load (E, G, J, Cw, L_Z, R0 : Real) return Result is
      R : Result := Check ("e", E, Positive_Only);
      Q : Real;
   begin
      if R.Success then
         R := Check ("g", G, Positive_Only);
      end if;
      if R.Success then
         R := Check ("j", J, Positive_Only);
      end if;
      if R.Success then
         R := Check ("cw", Cw, Not_Negative);
      end if;
      if R.Success then
         R := Check ("l_z", L_Z, Positive_Only);
      end if;
      if R.Success then
         R := Check ("r0", R0, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / L_Z;
      return Finite ((G * J + Q * Q * E * Cw) / R0 / R0);
   end Torsional_Load;

   function Flexural_Torsional_Symmetric (Py, Pz, H : Real) return Result is
      R    : Result := Check ("py", Py, Positive_Only);
      D, W : Real;
   begin
      if R.Success then
         R := Check ("pz", Pz, Positive_Only);
      end if;
      if R.Success then
         R := Check ("h", H, Positive_Only);
      end if;
      if R.Success and then H > 1.0 then
         R := (False, Invalid ("h", "must be at most 1"));
      end if;
      if not R.Success then
         return R;
      end if;
      D := S.Hypot (Py - Pz, 2.0 * Sqrt (1.0 - H) * Sqrt (Py) * Sqrt (Pz));
      W := (Py + Pz) + D;
      return Finite (2.0 * (Py / W) * Pz);
   end Flexural_Torsional_Symmetric;

   function Flexural_Torsional_Load
     (Px, Py, Pz, X0, Y0, R0 : Real) return Result
   is
      R             : Result := Check ("px", Px, Positive_Only);
      M, Xr, Yr, Zr : Real;
      A, B          : Real;
      Root          : S.Result;

      function Cubic (T : Real) return Real
      is ((T - Xr)
          * (T - Yr)
          * (T - Zr)
          - T * T * (A * (T - Yr) + B * (T - Xr)));
   begin
      if R.Success then
         R := Check ("py", Py, Positive_Only);
      end if;
      if R.Success then
         R := Check ("pz", Pz, Positive_Only);
      end if;
      if R.Success then
         R := Check ("x0", X0, Any_Finite);
      end if;
      if R.Success then
         R := Check ("y0", Y0, Any_Finite);
      end if;
      if R.Success then
         R := Check ("r0", R0, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      M := H.Min (H.Min (Px, Py), Pz);
      Xr := Px / M;
      Yr := Py / M;
      Zr := Pz / M;
      A := (X0 / R0) * (X0 / R0);
      B := (Y0 / R0) * (Y0 / R0);
      if A + B >= 1.0 then
         return (False, Invalid ("r0", "must satisfy r0^2 > x0^2 + y0^2"));
      end if;
      Root := S.Bisect (Cubic'Access, 0.0, 1.0);
      if not Root.Success then
         return (False, Root.Fault);
      end if;
      return Finite (Root.Value * M);
   end Flexural_Torsional_Load;

   function Torsional_Load
     (E, G, J, Cw, L_Z, R0 : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names  : constant String := "e,g,j,cw,l_z,r0";
      Us     : constant U.Vector :=
        [E.Std_Dev, G.Std_Dev, J.Std_Dev, Cw.Std_Dev, L_Z.Std_Dev, R0.Std_Dev];
      F      : constant Result :=
        Torsional_Load
          (E.Value, G.Value, J.Value, Cw.Value, L_Z.Value, R0.Value);
      Q2, R2 : Real;
   begin
      U.Check_Std_Dev (Names, Us);
      if not F.Success then
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      Q2 := (H.Pi / L_Z.Value) * (H.Pi / L_Z.Value);
      R2 := R0.Value * R0.Value;
      return
        U.Finish
          (Names,
           Us,
           F.Value,
           [Q2 * Cw.Value / R2,
            J.Value / R2,
            G.Value / R2,
            Q2 * E.Value / R2,
            -2.0 * Q2 * E.Value * Cw.Value / (L_Z.Value * R2),
            -2.0 * F.Value / R0.Value],
           Corr,
           U.Positive_Note
             (Names,
              [E.Value, G.Value, J.Value, Cw.Value, L_Z.Value, R0.Value],
              Us,
              At_Closed => 4));
   end Torsional_Load;

   function Torsional_Load (E, G, J, Cw, L_Z, R0 : U.Measured) return U.Output
   is (Torsional_Load (E, G, J, Cw, L_Z, R0, U.Identity (6)));

   function Flexural_Torsional_Symmetric
     (Py, Pz, Hh : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names   : constant String := "py,pz,h";
      Us      : constant U.Vector := [Py.Std_Dev, Pz.Std_Dev, Hh.Std_Dev];
      F       : constant Result :=
        Flexural_Torsional_Symmetric (Py.Value, Pz.Value, Hh.Value);
      A       : constant Real := Py.Value;
      B       : constant Real := Pz.Value;
      C       : constant Real := 1.0 - Hh.Value;
      D, N, W : Real;
      --  Only the lower end of the range (0, 1] is a near limit.
      Note    : constant U.Note :=
        U.First
          (U.Positive_Note ("py,pz", [A, B], [Py.Std_Dev, Pz.Std_Dev]),
           U.Limit ("h", Hh.Value, Hh.Std_Dev, 0.0, False));
   begin
      U.Check_Std_Dev (Names, Us);
      if not F.Success then
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      D := Math.Sqrt ((A - B) * (A - B) + 4.0 * C * A * B);
      N := 2.0 * A * B;
      W := A + B + D;
      if C > 0.0 then
         declare
            Da : constant Real := ((A - B) + 2.0 * C * B) / D;
            Db : constant Real := ((B - A) + 2.0 * C * A) / D;
            Dh : constant Real := -2.0 * A * B / D;
         begin
            return
              U.Finish
                (Names,
                 Us,
                 F.Value,
                 [(2.0 * B * W - N * (1.0 + Da)) / (W * W),
                  (2.0 * A * W - N * (1.0 + Db)) / (W * W),
                  -N * Dh / (W * W)],
                 Corr,
                 Note);
         end;
      end if;
      --  h = 1: the result is min (Py, Pz), a corner at Py = Pz.
      declare
         Near  : constant Boolean :=
           A = B
           or else 2.0 * U.Combine ([1.0, -1.0, 0.0], Us, Corr) >= abs (A - B);
         Slope : constant Real :=
           (if D > 0.0 then 2.0 * N * A * B / (D * W * W) else 0.0);
         Own   : constant U.Vector :=
           (if A < B then [1.0, 0.0, Slope] else [0.0, 1.0, Slope]);
         Other : constant U.Vector :=
           (if A < B then [0.0, 1.0, 0.0] else [1.0, 0.0, 0.0]);
      begin
         if not Near then
            return U.Finish (Names, Us, F.Value, Own, Corr, Note);
         elsif Hh.Std_Dev > 0.0 then
            return
              U.Unavailable_Result
                (3,
                 F.Value,
                 "h: the slope in h is infinite at h = 1 where py = pz,"
                 & " and py = pz is within two standard deviations");
         end if;
         return
           U.Finish
             (Names,
              Us,
              F.Value,
              (if U.Combine (Other, Us, Corr) > U.Combine (Own, Us, Corr)
               then Other
               else Own),
              Corr,
              U.Near_Limit_Note ("py"));
      end;
   end Flexural_Torsional_Symmetric;

   function Flexural_Torsional_Symmetric
     (Py, Pz, Hh : U.Measured) return U.Output
   is (Flexural_Torsional_Symmetric (Py, Pz, Hh, U.Identity (3)));
end Ricemath_Stability.Torsional;
