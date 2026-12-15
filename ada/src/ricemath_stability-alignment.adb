with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Alignment
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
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
   function Ends (Ga, Gb : Real) return Result;
   function Ends (Ga, Gb : Real) return Result is
      R : constant Result := Positive ("ga", Ga);
   begin
      return (if R.Success then Positive ("gb", Gb) else R);
   end Ends;
   function Bisect
     (F : not null access function (X : Real) return Real; Lo, Hi : Real)
      return Result;
   --  Rust bisection: exact endpoint, then bracket, then adjacent floats.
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
   --  Shared validation and search; each branch keeps the Rust operations.
   function Factor (Ga, Gb : Real; Braced : Boolean) return Result;
   function Factor (Ga, Gb : Real; Braced : Boolean) return Result is
      R    : Result := Ends (Ga, Gb);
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
      if not R.Success then
         return R;
      end if;
      if Braced then
         A := Ga * Gb * 0.25;
         B := (Ga + Gb) * 0.5;
      else
         A := Ga + Gb;
         B := Ga * Gb;
      end if;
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
   function Positive_K (Ga : Real) return Result
   is (if H.Is_Finite (Ga) and then Ga > 0.0
       then (True, Ga)
       else Bad ("k", "no positive end restraint gives this K"));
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
      return Positive_K (Num / Den);
   end Restraint;
   function G_For_K_Braced (K, Gb : Real) return Result
   is (Restraint (K, Gb, True));
   function G_For_K_Sway (K, Gb : Real) return Result
   is (Restraint (K, Gb, False));
   --  Stable f(v)=sin(v)-v*cos(v) or g(v)=v-sin(v), sharing the series.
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
end Ricemath_Stability.Alignment;
