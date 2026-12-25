with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Alignment
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type U.Note_Kind;
   function Finite (V : Real) return Result
   is (if H.Is_Finite (V) then (True, V) else (False, Not_Finite_Error));
   function Bad (Name, Reason : String) return Result
   is (False, Invalid (Name, Reason));
   function Positive (Name : String; V : Real) return Result
   is (if not H.Is_Finite (V)
       then Bad (Name, "must be finite")
       elsif V > 0.0
       then (True, V)
       else Bad (Name, "must be finite and greater than 0"));
   function Bisect
     (F : not null access function (X : Real) return Real; Lo, Hi : Real)
      return Result;
   function Bisect
     (F : not null access function (X : Real) return Real; Lo, Hi : Real)
      return Result
   is
      A     : Real := Lo;
      B     : Real := Hi;
      FA    : Real := F (A);
      FB    : Real := F (B);
      M, FM : Real;
   begin
      if FA = 0.0 then
         return (True, A);
      elsif FB = 0.0 then
         return (True, B);
      elsif not (FA < 0.0 and then FB > 0.0) then
         return (False, Not_Converged_Error (0));
      end if;
      for Step in 0 .. 2199 loop
         M := A + (B - A) * 0.5;
         if M <= A or else M >= B then
            return (True, (if abs FA <= abs FB then A else B));
         end if;
         FM := F (M);
         if FM < 0.0 then
            A := M;
            FA := FM;
         elsif FM > 0.0 then
            B := M;
            FB := FM;
         elsif FM = 0.0 then
            return (True, M);
         else
            return
              (False, Not_Converged_Error (Interfaces.Unsigned_32 (Step)));
         end if;
      end loop;
      return (False, Not_Converged_Error (2200));
   end Bisect;
   function Factor (Ga, Gb : Real; Braced : Boolean) return Result;
   function Factor (Ga, Gb : Real; Braced : Boolean) return Result is
      R    : Result := Positive ("ga", Ga);
      A, B : Real;
      function F (X : Real) return Real;
      function F (X : Real) return Real is
         S  : constant Real := Math.Sin (X);
         C  : constant Real := Math.Cos (X);
         XS : constant Real := X * S;
      begin
         return
           (if Braced
            then
              -(A * X * X * XS + B * (XS - X * X * C) + 2.0 * (1.0 - C) - XS)
            else
              (B * X * X - 36.0)
              * (if X > 0.0 then S / X else 1.0)
              - 6.0 * A * C);
      end F;
   begin
      if R.Success then
         R := Positive ("gb", Gb);
      end if;
      if not R.Success then
         return R;
      end if;
      A := (if Braced then Ga * Gb * 0.25 else Ga + Gb);
      B := (if Braced then (Ga + Gb) * 0.5 else Ga * Gb);
      R :=
        Bisect
          (F'Access,
           (if Braced then H.Pi else 0.0),
           (if Braced then 2.0 * H.Pi else H.Pi));
      return (if R.Success then Finite (H.Pi / R.Value) else R);
   end Factor;
   function K_Braced (Ga, Gb : Real) return Result
   is (Factor (Ga, Gb, True));
   function K_Sway (Ga, Gb : Real) return Result
   is (Factor (Ga, Gb, False));
   function Restraint (K, Gb : Real; Braced : Boolean) return Result;
   function Restraint (K, Gb : Real; Braced : Boolean) return Result is
      R                       : Result;
      X, CT, One_CT, Num, Den : Real;
   begin
      if not (H.Is_Finite (K)
              and then (if Braced then K > 0.5 and then K < 1.0 else K > 1.0))
      then
         return
           Bad
             ("k",
              (if Braced
               then "must be finite and in (1/2, 1)"
               else "must be finite and greater than 1"));
      end if;
      R := Positive ("gb", Gb);
      if not R.Success then
         return R;
      end if;
      X := H.Pi / K;
      CT := X * Math.Cos (X) / Math.Sin (X);
      if Braced then
         One_CT := 1.0 - CT;
         Num := 1.0 - 2.0 * Math.Tan (X * 0.5) / X - Gb * 0.5 * One_CT;
         Den := Gb * 0.25 * X * X + 0.5 * One_CT;
      else
         Num := 36.0 + 6.0 * Gb * CT;
         Den := Gb * X * X - 6.0 * CT;
      end if;
      Num := Num / Den;
      return
        (if H.Is_Finite (Num) and then Num > 0.0
         then (True, Num)
         else Bad ("k", "no positive end restraint gives this K"));
   end Restraint;
   function G_For_K_Braced (K, Gb : Real) return Result
   is (Restraint (K, Gb, True));
   function G_For_K_Sway (K, Gb : Real) return Result
   is (Restraint (K, Gb, False));
   function Fun (V : Real; Is_F : Boolean) return Real;
   function Fun (V : Real; Is_F : Boolean) return Real is
      V2     : constant Real := V * V;
      Term   : Real := V * V2 / 6.0;
      Sum    : Real := 0.0;
      Sign   : Real := 1.0;
      Weight : Real;
   begin
      if abs V > 1.0 then
         return
           (if Is_F
            then Math.Sin (V) - V * Math.Cos (V)
            else V - Math.Sin (V));
      end if;
      for K in 1 .. 14 loop
         Weight := (if Is_F then Real (2 * K) else 1.0);
         Sum := Sum + Sign * Weight * Term;
         Term := Term * V2 / (Real (2 * K + 2) * Real (2 * K + 3));
         Sign := -Sign;
      end loop;
      return Sum;
   end Fun;
   function Stability_Functions (P : Real) return Pair_Result is
      W, Half_W, Den : Real;
      S, SC          : Result;
   begin
      if not (H.Is_Finite (P) and then P >= 0.0 and then P < 4.0) then
         return (False, Invalid ("p", "must be finite and in [0, 4)"));
      elsif P = 0.0 then
         return (True, [4.0, 2.0]);
      end if;
      W := H.Pi * Math.Sqrt (P);
      Half_W := W * 0.5;
      Den := 4.0 * Math.Sin (Half_W) * Fun (Half_W, True);
      S := Finite (W * Fun (W, True) / Den);
      if not S.Success then
         return (False, S.Fault);
      end if;
      SC := Finite (W * Fun (W, False) / Den);
      return
        (if SC.Success
         then (True, [S.Value, SC.Value])
         else (False, SC.Fault));
   end Stability_Functions;
   Slope_Reason : constant String := "the root has no finite single slope";

   --  Implicit slopes of k = pi / x where R (x; ga, gb) = 0.
   function K_Output
     (Plain  : Result;
      Xs, Us : U.Vector;
      X, R_X : Real;
      R_G    : U.Vector;
      Corr   : U.Matrix) return U.Output;
   function K_Output
     (Plain  : Result;
      Xs, Us : U.Vector;
      X, R_X : Real;
      R_G    : U.Vector;
      Corr   : U.Matrix) return U.Output
   is
      Names : constant String := "ga,gb";
   begin
      U.Check_Std_Dev (Names, Us);
      if not Plain.Success then
         raise U.Invalid_Input with Display (Plain.Fault);
      end if;
      if not (R_X /= 0.0 and then H.Is_Finite (R_X)) then
         return U.Unavailable_Result (2, Plain.Value, Slope_Reason);
      end if;
      return
        U.Finish
          (Names,
           Us,
           Plain.Value,
           [H.Pi / (X * X) * R_G (1) / R_X, H.Pi / (X * X) * R_G (2) / R_X],
           Corr,
           U.Positive_Note (Names, Xs, Us));
   end K_Output;

   function K_Braced (Ga, Gb : U.Measured; Corr : U.Matrix) return U.Output is
      F  : constant Result := K_Braced (Ga.Value, Gb.Value);
      Us : constant U.Vector := [Ga.Std_Dev, Gb.Std_Dev];
      Xs : constant U.Vector := [Ga.Value, Gb.Value];
   begin
      if not F.Success then
         U.Check_Std_Dev ("ga,gb", Us);
         return K_Output (F, Xs, Us, 1.0, 1.0, [0.0, 0.0], Corr);
      end if;
      declare
         X   : constant Real := H.Pi / F.Value;
         S   : constant Real := Math.Sin (X);
         C   : constant Real := Math.Cos (X);
         A   : constant Real := Ga.Value * Gb.Value * 0.25;
         B   : constant Real := (Ga.Value + Gb.Value) * 0.5;
         R_X : constant Real :=
           A
           * (3.0 * X * X * S + X * X * X * C)
           + B * (S - X * C + X * X * S)
           + S
           - X * C;
         R_A : constant Real := X * X * X * S;
         R_B : constant Real := X * S - X * X * C;
      begin
         return
           K_Output
             (F,
              Xs,
              Us,
              X,
              R_X,
              [R_A * Gb.Value * 0.25 + R_B * 0.5,
               R_A * Ga.Value * 0.25 + R_B * 0.5],
              Corr);
      end;
   end K_Braced;

   function K_Braced (Ga, Gb : U.Measured) return U.Output
   is (K_Braced (Ga, Gb, U.Identity (2)));

   function K_Sway (Ga, Gb : U.Measured; Corr : U.Matrix) return U.Output is
      F  : constant Result := K_Sway (Ga.Value, Gb.Value);
      Us : constant U.Vector := [Ga.Std_Dev, Gb.Std_Dev];
      Xs : constant U.Vector := [Ga.Value, Gb.Value];
   begin
      if not F.Success then
         U.Check_Std_Dev ("ga,gb", Us);
         return K_Output (F, Xs, Us, 1.0, 1.0, [0.0, 0.0], Corr);
      end if;
      declare
         X    : constant Real := H.Pi / F.Value;
         S    : constant Real := Math.Sin (X);
         C    : constant Real := Math.Cos (X);
         Prod : constant Real := Ga.Value * Gb.Value;
         Sum  : constant Real := Ga.Value + Gb.Value;
         Sc   : constant Real := S / X;
         Sc_X : constant Real :=
           (if X < 1.0E-3
            then -X / 3.0 + X * X * X / 30.0
            else (X * C - S) / (X * X));
         R_X  : constant Real :=
           2.0 * Prod * X * Sc + (Prod * X * X - 36.0) * Sc_X + 6.0 * Sum * S;
         R_P  : constant Real := X * S;
         R_S  : constant Real := -6.0 * C;
      begin
         return
           K_Output
             (F,
              Xs,
              Us,
              X,
              R_X,
              [R_P * Gb.Value + R_S, R_P * Ga.Value + R_S],
              Corr);
      end;
   end K_Sway;

   function K_Sway (Ga, Gb : U.Measured) return U.Output
   is (K_Sway (Ga, Gb, U.Identity (2)));

   --  Note of the G functions: k near its range, gb near 0, then the output
   --  within two std_dev of 0 (named for the largest term of the slope).
   function G_Note
     (K, Gb         : U.Measured;
      K_Low, K_High : Real;
      Ga            : Real;
      G             : U.Vector;
      Corr          : U.Matrix) return U.Note;
   function G_Note
     (K, Gb         : U.Measured;
      K_Low, K_High : Real;
      Ga            : Real;
      G             : U.Vector;
      Corr          : U.Matrix) return U.Note
   is
      Us         : constant U.Vector := [K.Std_Dev, Gb.Std_Dev];
      Sd         : constant Real := U.Combine (G, Us, Corr);
      Range_Note : constant U.Note :=
        (if K.Std_Dev > 0.0
           and then (K.Value - 2.0 * K.Std_Dev <= K_Low
                     or else K.Value + 2.0 * K.Std_Dev >= K_High)
         then U.Near_Limit_Note ("k")
         else
           U.First
             (U.Positive_Note ("gb", [Gb.Value], [Gb.Std_Dev]), U.Clear));
   begin
      if Range_Note.Kind /= U.None then
         return Range_Note;
      end if;
      if Sd > 0.0 and then Ga - 2.0 * Sd <= 0.0 then
         return
           U.Near_Limit_Note
             (if abs (G (2) * Gb.Std_Dev) > abs (G (1) * K.Std_Dev)
              then "gb"
              else "k");
      end if;
      return U.Clear;
   end G_Note;

   function G_For_K_Braced
     (K, Gb : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names : constant String := "k,gb";
      Us    : constant U.Vector := [K.Std_Dev, Gb.Std_Dev];
      F     : constant Result := G_For_K_Braced (K.Value, Gb.Value);
   begin
      U.Check_Std_Dev (Names, Us);
      if not F.Success then
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      declare
         Ga     : constant Real := F.Value;
         X      : constant Real := H.Pi / K.Value;
         S      : constant Real := Math.Sin (X);
         C      : constant Real := Math.Cos (X);
         Ct     : constant Real := X * C / S;
         One_Ct : constant Real := 1.0 - Ct;
         One_X  : constant Real := -(C / S - X / (S * S));
         T      : constant Real := Math.Tan (X * 0.5);
         Sec2   : constant Real := 1.0 + T * T;
         Den    : constant Real := Gb.Value * 0.25 * X * X + 0.5 * One_Ct;
         Num_X  : constant Real :=
           -2.0 * (0.5 * X * Sec2 - T) / (X * X) - Gb.Value * 0.5 * One_X;
         Den_X  : constant Real := Gb.Value * 0.5 * X + 0.5 * One_X;
         Ga_K   : constant Real := (Num_X - Ga * Den_X) / Den * (-X / K.Value);
         Ga_Gb  : constant Real := (-0.5 * One_Ct - Ga * 0.25 * X * X) / Den;
         G      : constant U.Vector := [Ga_K, Ga_Gb];
      begin
         return
           U.Finish
             (Names, Us, Ga, G, Corr, G_Note (K, Gb, 0.5, 1.0, Ga, G, Corr));
      end;
   end G_For_K_Braced;

   function G_For_K_Braced (K, Gb : U.Measured) return U.Output
   is (G_For_K_Braced (K, Gb, U.Identity (2)));

   function G_For_K_Sway (K, Gb : U.Measured; Corr : U.Matrix) return U.Output
   is
      Names : constant String := "k,gb";
      Us    : constant U.Vector := [K.Std_Dev, Gb.Std_Dev];
      F     : constant Result := G_For_K_Sway (K.Value, Gb.Value);
   begin
      U.Check_Std_Dev (Names, Us);
      if not F.Success then
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      declare
         Ga   : constant Real := F.Value;
         X    : constant Real := H.Pi / K.Value;
         S    : constant Real := Math.Sin (X);
         C    : constant Real := Math.Cos (X);
         Ct   : constant Real := X * C / S;
         Ct_X : constant Real := C / S - X / (S * S);
         Den  : constant Real := Gb.Value * X * X - 6.0 * Ct;
         Ga_X : constant Real :=
           (6.0 * Gb.Value * Ct_X - Ga * (2.0 * Gb.Value * X - 6.0 * Ct_X))
           / Den;
         G    : constant U.Vector :=
           [Ga_X * (-X / K.Value), (6.0 * Ct - Ga * X * X) / Den];
         Note : constant U.Note :=
           G_Note (K, Gb, 1.0, H.Infinity, Ga, G, Corr);
      begin
         return U.Finish (Names, Us, Ga, G, Corr, Note);
      end;
   end G_For_K_Sway;

   function G_For_K_Sway (K, Gb : U.Measured) return U.Output
   is (G_For_K_Sway (K, Gb, U.Identity (2)));

   --  Slopes of the two outputs of Stability_Functions in p (series for
   --  pi^2 p <= 4, direct form above; the limit at 0).
   function Stability_Slopes (P : Real) return U.Vector;
   function Stability_Slopes (P : Real) return U.Vector is
      Pi2 : constant Real := H.Pi * H.Pi;
      Z   : constant Real := Pi2 * P;
   begin
      if Z <= 4.0 then
         declare
            F, Df, G, Dg, Ff, Dff, Sv, Dsv : Real := 0.0;
            Pz, Pq, Last_Pz, Last_Pq       : Real := 1.0;
            Fact_Prev, Sign                : Real := 1.0;
            Fact, A, B, Sk, Nf             : Real;
         begin
            for N in 1 .. 16 loop
               Nf := Real (N);
               Fact := Fact_Prev * (2.0 * Nf) * (2.0 * Nf + 1.0);
               A := Sign * 2.0 * Nf / Fact;
               B := Sign / Fact;
               Sk := Sign / Fact_Prev;
               F := F + A * Pz;
               G := G + B * Pz;
               Ff := Ff + A * Pq;
               Sv := Sv + Sk * Pq;
               if N > 1 then
                  Df := Df + A * (Nf - 1.0) * Last_Pz;
                  Dg := Dg + B * (Nf - 1.0) * Last_Pz;
                  Dff := Dff + A * (Nf - 1.0) * Last_Pq * 0.25;
                  Dsv := Dsv + Sk * (Nf - 1.0) * Last_Pq * 0.25;
               end if;
               Last_Pz := Pz;
               Last_Pq := Pq;
               Pz := Pz * Z;
               Pq := Pq * Z * 0.25;
               Fact_Prev := Fact;
               Sign := -Sign;
            end loop;
            declare
               Q  : constant Real := Sv * Ff;
               Dq : constant Real := Dsv * Ff + Sv * Dff;
               C1 : constant Real := 4.0 * F / Q;
               C2 : constant Real := 4.0 * G / Q;
            begin
               return
                 [Pi2 * (4.0 * Df - C1 * Dq) / Q,
                  Pi2 * (4.0 * Dg - C2 * Dq) / Q];
            end;
         end;
      end if;
      declare
         W     : constant Real := H.Pi * Math.Sqrt (P);
         Hw    : constant Real := 0.5 * W;
         Sh    : constant Real := Math.Sin (Hw);
         Ch    : constant Real := Math.Cos (Hw);
         Fw    : constant Real := Math.Sin (W) - W * Math.Cos (W);
         Fh    : constant Real := Sh - Hw * Ch;
         Gw    : constant Real := W - Math.Sin (W);
         Hs    : constant Real := Math.Sin (0.5 * W);
         Den   : constant Real := 4.0 * Sh * Fh;
         Den_S : constant Real := 2.0 * (Ch * Fh + Hw * Sh * Sh);
         N1    : constant Real := W * Fw;
         N2    : constant Real := W * Gw;
         Dn1   : constant Real := Fw + W * W * Math.Sin (W);
         Dn2   : constant Real := Gw + W * 2.0 * Hs * Hs;
         Dw_Dp : constant Real := Pi2 / (2.0 * W);
      begin
         return
           [(Dn1 - N1 / Den * Den_S) / Den * Dw_Dp,
            (Dn2 - N2 / Den * Den_S) / Den * Dw_Dp];
      end;
   end Stability_Slopes;

   function Stability_Functions
     (P : U.Measured; Corr : U.Matrix) return Pair_Output
   is
      Names : constant String := "p";
      Us    : constant U.Vector := [P.Std_Dev];
      F     : constant Pair_Result := Stability_Functions (P.Value);
   begin
      U.Check_Std_Dev (Names, Us);
      if not F.Success then
         raise U.Invalid_Input with Display (F.Fault);
      end if;
      declare
         Pv    : constant Real := P.Value;
         Sd    : constant Real := P.Std_Dev;
         Note  : constant U.Note :=
           (if Sd > 0.0
              and then (Pv - 2.0 * Sd < 0.0 or else Pv + 2.0 * Sd >= 4.0)
            then U.Near_Limit_Note ("p")
            else U.Clear);
         Slope : constant U.Vector := Stability_Slopes (Pv);
      begin
         return
           (First  =>
              U.Finish (Names, Us, F.Value (1), [Slope (1)], Corr, Note),
            Second =>
              U.Finish (Names, Us, F.Value (2), [Slope (2)], Corr, Note));
      end;
   end Stability_Functions;

   function Stability_Functions (P : U.Measured) return Pair_Output
   is (Stability_Functions (P, U.Identity (1)));
end Ricemath_Stability.Alignment;
