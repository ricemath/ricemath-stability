with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Ltb
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Mode is (Positive_Only, Not_Negative, Any_Finite);

   --  Keep IEEE intermediates out of the elementary function contracts.
   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Section (E, G, Iy, J, Cw : Real) return Result;
   function Hypot (X, Y : Real) return Real;

   --  Rust check_positive, check_nonnegative and check_finite.
   function Check (Name : String; Value : Real; M : Mode) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif M = Positive_Only and then Value <= 0.0
       then (False, Invalid (Name, "must be finite and greater than 0"))
       elsif M = Not_Negative and then Value < 0.0
       then (False, Invalid (Name, "must be finite and not negative"))
       else (True, Value));

   --  The four section inputs and Cw, in argument order.
   function Section (E, G, Iy, J, Cw : Real) return Result is
      R : Result := Check ("e", E, Positive_Only);
   begin
      if R.Success then
         R := Check ("g", G, Positive_Only);
      end if;
      if R.Success then
         R := Check ("iy", Iy, Positive_Only);
      end if;
      if R.Success then
         R := Check ("j", J, Positive_Only);
      end if;
      if R.Success then
         R := Check ("cw", Cw, Not_Negative);
      end if;
      return R;
   end Section;

   --  sqrt (x^2 + y^2) without overflow of the squares (libm hypot role).
   function Hypot (X, Y : Real) return Real is
      Big   : constant Real := H.Max (abs X, abs Y);
      Small : constant Real := H.Min (abs X, abs Y);
      Ratio : Real;
   begin
      if not H.Is_Finite (Big) or else Big = 0.0 then
         return Big;
      end if;
      Ratio := Small / Big;
      return Big * Sqrt (1.0 + Ratio * Ratio);
   end Hypot;

   function Ltb_Moment (E, G, Iy, J, Cw, L, K, Kw : Real) return Result is
      R     : Result := Section (E, G, Iy, J, Cw);
      Q, Qw : Real;
   begin
      if R.Success then
         R := Check ("l", L, Positive_Only);
      end if;
      if R.Success then
         R := Check ("k", K, Positive_Only);
      end if;
      if R.Success then
         R := Check ("kw", Kw, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / (K * L);
      Qw := H.Pi / (Kw * L);
      return Finite (Q * Sqrt (E * Iy) * Sqrt (G * J + Qw * Qw * E * Cw));
   end Ltb_Moment;

   function Ltb_Length (E, G, Iy, J, Cw, M : Real) return Result is
      R     : Result := Section (E, G, Iy, J, Cw);
      Gj, D : Real;
   begin
      if R.Success then
         R := Check ("m", M, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Gj := G * J;
      D := Hypot (Gj, 2.0 * M * Sqrt (Cw / Iy));
      return Finite (H.Pi / M * Sqrt (E * Iy) * Sqrt ((Gj + D) * 0.5));
   end Ltb_Length;

   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : Real) return Result
   is
      R                         : Result := Section (E, G, Iy, J, Cw);
      Q, Py, A, C, Root, Factor : Real;
   begin
      if R.Success then
         R := Check ("beta_x", Beta_X, Any_Finite);
      end if;
      if R.Success then
         R := Check ("l", L, Positive_Only);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := H.Pi / L;
      Py := Q * Q * E * Iy;
      A := Beta_X * 0.5;
      C := Cw / Iy + G * J / Py;
      Root := Sqrt (A * A + C);
      Factor := (if A >= 0.0 then A + Root else C / (Root - A));
      return Finite (Py * Factor);
   end Ltb_Moment_Monosymmetric;

   function Ltb_Moment
     (E, G, Iy, J, Cw, L, K, Kw : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names        : constant String := "e,g,iy,j,cw,l,k,kw";
      Xs           : constant U.Vector :=
        [E.Value,
         G.Value,
         Iy.Value,
         J.Value,
         Cw.Value,
         L.Value,
         K.Value,
         Kw.Value];
      Us           : constant U.Vector :=
        [E.Std_Dev,
         G.Std_Dev,
         Iy.Std_Dev,
         J.Std_Dev,
         Cw.Std_Dev,
         L.Std_Dev,
         K.Std_Dev,
         Kw.Std_Dev];
      F            : constant Result :=
        Ltb_Moment
          (Xs (1), Xs (2), Xs (3), Xs (4), Xs (5), Xs (6), Xs (7), Xs (8));
      Q, A, M, Ecq : Real;
   begin
      if not F.Success then
         U.Check_Std_Dev (Names, Us);
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      Q := (H.Pi / (Xs (8) * Xs (6))) * (H.Pi / (Xs (8) * Xs (6)));
      A := Xs (2) * Xs (4) + Q * Xs (1) * Xs (5);
      M := F.Value;
      Ecq := Xs (1) * Xs (5) * Q / A;
      return
        U.Finish
          (Names,
           Us,
           M,
           [M * (0.5 / Xs (1) + 0.5 * Q * Xs (5) / A),
            M * 0.5 * Xs (4) / A,
            M * 0.5 / Xs (3),
            M * 0.5 * Xs (2) / A,
            M * 0.5 * Q * Xs (1) / A,
            M * (-1.0 / Xs (6) - Ecq / Xs (6)),
            -M / Xs (7),
            -M * Ecq / Xs (8)],
           Corr,
           U.Positive_Note (Names, Xs, Us, At_Closed => 5));
   end Ltb_Moment;
   function Ltb_Moment (E, G, Iy, J, Cw, L, K, Kw : U.Measured) return U.Output
   is (Ltb_Moment (E, G, Iy, J, Cw, L, K, Kw, U.Identity (8)));

   function Ltb_Length
     (E, G, Iy, J, Cw, M : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names             : constant String := "e,g,iy,j,cw,m";
      Xs                : constant U.Vector :=
        [E.Value, G.Value, Iy.Value, J.Value, Cw.Value, M.Value];
      Us                : constant U.Vector :=
        [E.Std_Dev, G.Std_Dev, Iy.Std_Dev, J.Std_Dev, Cw.Std_Dev, M.Std_Dev];
      F                 : constant Result :=
        Ltb_Length (Xs (1), Xs (2), Xs (3), Xs (4), Xs (5), Xs (6));
      Cc, Gj, D, P, Len : Real;
      function Lp (Dgj, Dm, Dc : Real) return Real
      is ((Dgj
           + (Gj * Dgj + 4.0 * Xs (6) * Cc * Dm + 2.0 * Xs (6) * Xs (6) * Dc)
             / D)
          / 2.0
          / P);
   begin
      if not F.Success then
         U.Check_Std_Dev (Names, Us);
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      Cc := Xs (5) / Xs (3);
      Gj := Xs (2) * Xs (4);
      D := Sqrt (Gj * Gj + 4.0 * Xs (6) * Xs (6) * Cc);
      P := (Gj + D) / 2.0;
      Len := F.Value;
      return
        U.Finish
          (Names,
           Us,
           Len,
           [Len * 0.5 / Xs (1),
            Len * 0.5 * Lp (Xs (4), 0.0, 0.0),
            Len
            * (0.5
               / Xs (3)
               + 0.5 * Lp (0.0, 0.0, -Xs (5) / (Xs (3) * Xs (3)))),
            Len * 0.5 * Lp (Xs (2), 0.0, 0.0),
            Len * 0.5 * Lp (0.0, 0.0, 1.0 / Xs (3)),
            Len * (-1.0 / Xs (6) + 0.5 * Lp (0.0, 1.0, 0.0))],
           Corr,
           U.Positive_Note (Names, Xs, Us, At_Closed => 5));
   end Ltb_Length;
   function Ltb_Length (E, G, Iy, J, Cw, M : U.Measured) return U.Output
   is (Ltb_Length (E, G, Iy, J, Cw, M, U.Identity (6)));

   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names                          : constant String :=
        "e,g,iy,j,cw,beta_x,l";
      Xs                             : constant U.Vector :=
        [E.Value, G.Value, Iy.Value, J.Value, Cw.Value, Beta_X.Value, L.Value];
      Us                             : constant U.Vector :=
        [E.Std_Dev,
         G.Std_Dev,
         Iy.Std_Dev,
         J.Std_Dev,
         Cw.Std_Dev,
         Beta_X.Std_Dev,
         L.Std_Dev];
      F                              : constant Result :=
        Ltb_Moment_Monosymmetric
          (Xs (1), Xs (2), Xs (3), Xs (4), Xs (5), Xs (6), Xs (7));
      Py, A, C2, C, Root, Fv, Fa, Fc : Real;
      function Df (Dpy, Da, Dc : Real) return Real
      is (Fv * Dpy + Py * (Fa * Da + Fc * Dc));
   begin
      if not F.Success then
         U.Check_Std_Dev (Names, Us);
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      Py := H.Pi * H.Pi * Xs (1) * Xs (3) / (Xs (7) * Xs (7));
      A := 0.5 * Xs (6);
      C2 := Xs (2) * Xs (4) / Py;
      C := Xs (5) / Xs (3) + C2;
      Root := Sqrt (A * A + C);
      Fv := (if A >= 0.0 then A + Root else C / (Root - A));
      Fa := (if A >= 0.0 then (Root + A) / Root else C / (Root * (Root - A)));
      Fc := 0.5 / Root;
      declare
         Wx : U.Vector := Xs;
         Wu : U.Vector := Us;
      begin
         --  Beta_X is any finite real: it has no limit to warn about.
         Wx (6) := 1.0;
         Wu (6) := 0.0;
         return
           U.Finish
             (Names,
              Us,
              F.Value,
              [Df (Py / Xs (1), 0.0, -C2 / Xs (1)),
               Df (0.0, 0.0, C2 / Xs (2)),
               Df
                 (Py / Xs (3), 0.0, -Xs (5) / (Xs (3) * Xs (3)) - C2 / Xs (3)),
               Df (0.0, 0.0, C2 / Xs (4)),
               Df (0.0, 0.0, 1.0 / Xs (3)),
               Df (0.0, 0.5, 0.0),
               Df (-2.0 * Py / Xs (7), 0.0, 2.0 * C2 / Xs (7))],
              Corr,
              U.Positive_Note (Names, Wx, Wu, At_Closed => 5));
      end;
   end Ltb_Moment_Monosymmetric;
   function Ltb_Moment_Monosymmetric
     (E, G, Iy, J, Cw, Beta_X, L : U.Measured) return U.Output
   is (Ltb_Moment_Monosymmetric (E, G, Iy, J, Cw, Beta_X, L, U.Identity (7)));
end Ricemath_Stability.Ltb;
