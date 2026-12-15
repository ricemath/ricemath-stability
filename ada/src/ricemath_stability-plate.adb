with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Solve;

package body Ricemath_Stability.Plate
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   package S is new Ricemath_Stability.Solve (Real);

   Pi_64 : constant Long_Float := 3.141592653589793;

   function Sqrt (Value : Real) return Real
   is (if H.Is_Finite (Value) then Math.Sqrt (Value) else Value);

   function Finite (Value : Real) return Result
   is (if H.Is_Finite (Value)
       then (True, Value)
       else (False, Not_Finite_Error));

   function Fail (Fault : Error) return Pair_Result
   is (False, Fault);

   --  Rust check_positive.
   function Positive (Name : String; Value : Real) return Result
   is (if not H.Is_Finite (Value)
       then (False, Invalid (Name, "must be finite"))
       elsif Value <= 0.0
       then (False, Invalid (Name, "must be finite and greater than 0"))
       else (True, Value));

   --  Rust check_phi.
   function Check_Phi (Phi : Real) return Result
   is (if not H.Is_Finite (Phi)
       then (False, Invalid ("phi", "must be finite"))
       elsif Phi > 2.0
       then (False, Invalid ("phi", "must be finite and at most 2"))
       else (True, Phi));

   --  Rust check_nu.
   function Check_Nu (Nu : Real) return Result
   is (if not H.Is_Finite (Nu)
       then (False, Invalid ("nu", "must be finite"))
       elsif Nu <= -1.0 or else Nu > 0.5
       then
         (False,
          Invalid
            ("nu", "must be finite, greater than -1 and at most 1/2"))
       else (True, Nu));

   function Compression_K (M, Alpha : Real) return Real;
   function Biaxial_K (M, Alpha, Phi : Real) return Real;
   function Smaller (K0, M0, K1, M1 : Real) return Pair_Result;
   function Clamped_K (Alpha, M : Real) return Result;
   function Free_Edge_F (Alpha, Nu, K : Real) return Result;

   function Compression_K (M, Alpha : Real) return Real is
      V : constant Real := M / Alpha + Alpha / M;
   begin
      return V * V;
   end Compression_K;

   function Biaxial_K (M, Alpha, Phi : Real) return Real is
      Mu  : constant Real := (M / Alpha) * (M / Alpha);
      Den : constant Real := Mu + Phi;
      Sum : Real;
   begin
      if Den <= 0.0 then
         return H.Infinity;
      end if;
      Sum := Mu + 1.0;
      return (Sum * Sum) / Den;
   end Biaxial_K;

   --  The pair with the smaller coefficient; the first on a tie.
   function Smaller (K0, M0, K1, M1 : Real) return Pair_Result is
      K : constant Real := (if K1 < K0 then K1 else K0);
      M : constant Real := (if K1 < K0 then M1 else M0);
   begin
      if not H.Is_Finite (K) or else not H.Is_Finite (M) then
         return Fail (Not_Finite_Error);
      end if;
      return (True, K, M);
   end Smaller;

   function Plate_K_Compression (Alpha : Real) return Pair_Result is
      R      : constant Result := Positive ("alpha", Alpha);
      M0, M1 : Real;
   begin
      if not R.Success then
         return Fail (R.Fault);
      end if;
      M0 := H.Max (Real'Floor (Alpha), 1.0);
      M1 := M0 + 1.0;
      return
        Smaller
          (Compression_K (M0, Alpha), M0, Compression_K (M1, Alpha), M1);
   end Plate_K_Compression;

   function Plate_K_Biaxial (Alpha, Phi : Real) return Pair_Result is
      R      : Result := Positive ("alpha", Alpha);
      X      : Real;
      M0, M1 : Real;
   begin
      if R.Success then
         R := Check_Phi (Phi);
      end if;
      if not R.Success then
         return Fail (R.Fault);
      end if;
      X := Alpha * Sqrt (H.Max (1.0 - 2.0 * Phi, 0.0));
      M0 := H.Max (Real'Floor (X), 1.0);
      M1 := M0 + 1.0;
      return
        Smaller
          (Biaxial_K (M0, Alpha, Phi), M0,
           Biaxial_K (M1, Alpha, Phi), M1);
   end Plate_K_Biaxial;

   function Plate_Critical_Stress (K, E, Nu, T, B : Real) return Result is
      R : Result := Positive ("k", K);
      Q : Real;
   begin
      if R.Success then
         R := Positive ("e", E);
      end if;
      if R.Success then
         R := Check_Nu (Nu);
      end if;
      if R.Success then
         R := Positive ("t", T);
      end if;
      if R.Success then
         R := Positive ("b", B);
      end if;
      if not R.Success then
         return R;
      end if;
      Q := T / B;
      return
        Finite
          (K * (H.Pi * H.Pi) * E / (12.0 * ((1.0 - Nu) * (1.0 + Nu)))
           * Q * Q);
   end Plate_Critical_Stress;

   --  Coefficient of the clamped plate for m half waves.
   function Clamped_K (Alpha, M : Real) return Result is
      Q       : constant Real := H.Frac_Pi_2 / (Alpha / M);
      Factor  : constant Real := 2.0 / H.Pi;
      Leading : constant Real := Factor * Q;
      Root    : S.Result;
      V       : Real;

      function Residual (Z : Real) return Real;
      function Residual (Z : Real) return Real is
         Radius : constant Real := S.Hypot (Z, Sqrt (2.0) * Q);
         Tanh   : constant Real :=
           Real (Math64.Tanh (H.To_F64 (Radius)));
      begin
         return -(Z / Radius * Math.Sin (Z) + Tanh * Math.Cos (Z));
      end Residual;
   begin
      if not H.Is_Finite (Q) or else not H.Is_Finite (Leading * Leading)
      then
         return (False, Not_Finite_Error);
      end if;
      Root := S.Bisect (Residual'Access, H.Frac_Pi_2, H.Pi);
      if not Root.Success then
         return (False, Root.Fault);
      end if;
      V := Factor * (Root.Value * (Root.Value / Q) + Q);
      return Finite (V * V);
   end Clamped_K;

   function Plate_K_Compression_Clamped (Alpha : Real) return Pair_Result is
      R         : constant Result := Positive ("alpha", Alpha);
      Lo, Hi    : Real;
      Mid       : Real;
      Best      : Pair_Result;
      K, K_Next : Result;
      M         : Real;
      Low_Ratio : constant Real := H.From_F64 (0.7);
      Up_Ratio  : constant Real := H.From_F64 (0.6);
   begin
      if not R.Success then
         return Fail (R.Fault);
      end if;
      Lo := H.Max (Real'Floor (Alpha / Low_Ratio), 1.0);
      Hi := Real'Floor (Alpha / Up_Ratio) + 1.0;
      if not H.Is_Finite (Hi) then
         return Fail (Not_Finite_Error);
      end if;
      if Hi >= 2.0 / H.Epsilon then
         return Fail (Not_Converged_Error (0));
      end if;
      while Hi - Lo > 256.0 loop
         Mid := Lo + Real'Floor ((Hi - Lo) * 0.5);
         K := Clamped_K (Alpha, Mid);
         if not K.Success then
            return Fail (K.Fault);
         end if;
         K_Next := Clamped_K (Alpha, Mid + 1.0);
         if not K_Next.Success then
            return Fail (K_Next.Fault);
         end if;
         if K.Value <= K_Next.Value then
            Hi := Mid;
         else
            Lo := Mid + 1.0;
         end if;
      end loop;
      K := Clamped_K (Alpha, Lo);
      if not K.Success then
         return Fail (K.Fault);
      end if;
      Best := (True, K.Value, Lo);
      M := Lo + 1.0;
      while M <= Hi loop
         K := Clamped_K (Alpha, M);
         if not K.Success then
            return Fail (K.Fault);
         end if;
         Best := Smaller (Best.K, Best.M, K.Value, M);
         if not Best.Success then
            return Best;
         end if;
         M := M + 1.0;
      end loop;
      return Best;
   end Plate_K_Compression_Clamped;

   --  The free-edge residual, evaluated in binary64 as the Rust code does.
   function Free_Edge_F (Alpha, Nu, K : Real) return Result is
      Alpha_64 : constant Long_Float := H.To_F64 (Alpha);
      Nu_64    : constant Long_Float := H.To_F64 (Nu);
      Q        : constant Long_Float := Pi_64 / Alpha_64;
      Sq       : constant Long_Float :=
        Pi_64 * Math64.Sqrt (H.To_F64 (K));
      A        : constant Long_Float := Math64.Sqrt (Sq * Q + Q * Q);
      Diff     : constant Long_Float := Sq * Q - Q * Q;
      B        : constant Long_Float :=
        Math64.Sqrt (if Diff > 0.0 then Diff else 0.0);
      U        : constant Long_Float := A * A - Nu_64 * Q * Q;
      V        : constant Long_Float := B * B + Nu_64 * Q * Q;
   begin
      return
        Finite
          (Real
             (B * (U * U) * Math64.Tanh (A) * Math64.Cos (B)
              - A * (V * V) * Math64.Sin (B)));
   end Free_Edge_F;

   function Plate_K_Compression_Free_Edge
     (Alpha, Nu : Real) return Result
   is
      R           : Result := Positive ("alpha", Alpha);
      Lo, Hi      : Real;
      Ratio, Kp, K : Real;
      Fp, F       : Result;
      Sign        : Real;
      Root        : S.Result;

      function Signed (X : Real) return Real;
      function Signed (X : Real) return Real is
         V : constant Result := Free_Edge_F (Alpha, Nu, X);
      begin
         return (if V.Success then Sign * V.Value else H.Nan);
      end Signed;
   begin
      if R.Success then
         R := Check_Nu (Nu);
      end if;
      if R.Success and then Nu < 0.0 then
         R := (False, Invalid ("nu", "must be nonnegative"));
      end if;
      if not R.Success then
         return R;
      end if;
      R := Finite (1.0 / (Alpha * Alpha));
      if not R.Success then
         return R;
      end if;
      Lo := R.Value;
      R := Finite ((Alpha + 1.0 / Alpha) * (Alpha + 1.0 / Alpha));
      if not R.Success then
         return R;
      end if;
      Hi := R.Value;
      Ratio :=
        Real
          (Math64.Exp
             (Math64.Log (H.To_F64 (Hi) / H.To_F64 (Lo)) / 64.0));
      Kp := Lo * Ratio;
      Fp := Free_Edge_F (Alpha, Nu, Kp);
      if not Fp.Success then
         return Fp;
      end if;
      for Step in 2 .. 64 loop
         K := (if Step = 64 then Hi else Kp * Ratio);
         F := Free_Edge_F (Alpha, Nu, K);
         if not F.Success then
            return F;
         end if;
         if Fp.Value = 0.0 then
            return (True, Kp);
         end if;
         if (Fp.Value < 0.0 and then F.Value > 0.0)
           or else (Fp.Value > 0.0 and then F.Value < 0.0)
         then
            Sign := (if Fp.Value < 0.0 then 1.0 else -1.0);
            Root := S.Bisect (Signed'Access, Kp, K);
            return (if Root.Success then (True, Root.Value)
                    else (False, Root.Fault));
         end if;
         Kp := K;
         Fp := F;
      end loop;
      return
        (False,
         Invalid
           ("alpha", "the lowest root is not inside the search interval"));
   end Plate_K_Compression_Free_Edge;
end Ricemath_Stability.Plate;
