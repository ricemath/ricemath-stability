with Ada.Command_Line;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Stability.Beamcolumn;
with Ricemath_Stability.Euler;
with Ricemath_Stability.Float_Helpers;
with Ricemath_Stability.Johnson;
with Ricemath_Stability.Ltb;
with Ricemath_Stability.Torsional;
with Ricemath_Stability.Alignment;
with Ricemath_Stability.Plate;

--  Checks the uncertain overloads of the Euler functions against the rows of
--  tests/data/uncertain_reference.tsv (argument 1). Prints "UNCERTAIN OK" or
--  the first failure and exits with status 1.

procedure Uncertain_Check
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   subtype Real is Long_Float;
   package E is new Ricemath_Stability.Euler (Real);
   package B is new Ricemath_Stability.Beamcolumn (Real);
   package J is new Ricemath_Stability.Johnson (Real);
   package T is new Ricemath_Stability.Ltb (Real);
   package TO is new Ricemath_Stability.Torsional (Real);
   package AL is new Ricemath_Stability.Alignment (Real);
   package PL is new Ricemath_Stability.Plate (Real);
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type E.U.Note_Kind;
   use type B.U.Note_Kind;
   use type J.U.Note_Kind;
   use type TO.U.Note_Kind;
   Failures : Natural := 0;

   procedure Check (Ok : Boolean; What : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Near (Got, Want : Real) return Boolean
   is (abs (Got - Want) <= 1.0E-9 * abs Want + 1.0E-12);

   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = N then Line (First .. Line'Last) else "");
   end Field;

   function Item (List : String; N : Positive) return Real is
      First : Positive := List'First;
      Count : Positive := 1;
   begin
      for I in List'Range loop
         if List (I) = ',' then
            if Count = N then
               return Real'Value (List (First .. I - 1));
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Real'Value (List (First .. List'Last));
   end Item;

   function Linked (N : Positive) return E.U.Matrix
   is [1 .. N => [1 .. N => 1.0]];

   function Linked_B (N : Positive) return B.U.Matrix
   is [1 .. N => [1 .. N => 1.0]];

   procedure Row (Line : String) is
      Name   : constant String := Field (Line, 1);
      Xs     : constant String := Field (Line, 2);
      Us     : constant String := Field (Line, 3);
      Link   : constant Boolean := Field (Line, 4) = "linked";
      Grad   : constant String := Field (Line, 5);
      Want   : constant Real := Item (Field (Line, 6), 1);
      N      : constant Positive := (if Name = "euler_load" then 3 else 2);
      Corr   : constant E.U.Matrix :=
        (if Link then Linked (N) else E.U.Identity (N));
      M      : array (1 .. 3) of E.U.Measured;
      Got    : E.U.Output (N);
      Plain  : E.Result;
   begin
      for K in 1 .. N loop
         M (K) := (Item (Xs, K), Item (Us, K));
      end loop;
      if Name = "euler_load" then
         Got := E.Euler_Load (M (1), M (2), M (3), Corr);
         Plain := E.Euler_Load (M (1).Value, M (2).Value, M (3).Value);
      elsif Name = "euler_stress" then
         Got := E.Euler_Stress (M (1), M (2), Corr);
         Plain := E.Euler_Stress (M (1).Value, M (2).Value);
      else
         Got := E.Euler_Slenderness (M (1), M (2), Corr);
         Plain := E.Euler_Slenderness (M (1).Value, M (2).Value);
      end if;
      Check (E.U.Value (Got) = Plain.Value, Name & ": value bits");
      for K in 1 .. N loop
         Check (Near (Got.Gradient (K), Item (Grad, K)), Name & ": gradient");
      end loop;
      declare
         Scale : Real := 0.0;
      begin
         for K in 1 .. N loop
            Scale := Scale + abs (Got.Gradient (K) * M (K).Std_Dev);
         end loop;
         --  Linked inputs cancel to 0 and the square root keeps sqrt(eps) of it.
         Check (abs (Got.Std_Dev - Want) <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
                Name & ": std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
      end;
   end Row;

   function Is_Beam (Name : String) return Boolean
   is (Name in "amplification_uniform_load" | "amplification_point_load"
              | "amplification_fixed_uniform_end"
              | "amplification_fixed_uniform_mid"
              | "amplification_fixed_point_load"
              | "deflection_amplification_uniform_load"
              | "deflection_amplification_point_load"
              | "deflection_amplification_fixed_uniform_load"
              | "deflection_amplification_fixed_point_load");

   --  One row of a beam-column function of p alone: value bits against the
   --  plain call, gradient and std_dev against the reference.
   procedure Beam_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      P    : constant B.U.Measured :=
        (Item (Field (Line, 2), 1), Item (Field (Line, 3), 1));
      Want : constant Real := Item (Field (Line, 6), 1);
      Grad : constant Real := Item (Field (Line, 5), 1);
      Got  : B.U.Output (1);
      Plain : B.Result;
   begin
      if Name = "amplification_uniform_load" then
         Got := B.Amplification_Uniform_Load (P);
         Plain := B.Amplification_Uniform_Load (P.Value);
      elsif Name = "amplification_point_load" then
         Got := B.Amplification_Point_Load (P);
         Plain := B.Amplification_Point_Load (P.Value);
      elsif Name = "amplification_fixed_uniform_end" then
         Got := B.Amplification_Fixed_Uniform_End (P);
         Plain := B.Amplification_Fixed_Uniform_End (P.Value);
      elsif Name = "amplification_fixed_uniform_mid" then
         Got := B.Amplification_Fixed_Uniform_Mid (P);
         Plain := B.Amplification_Fixed_Uniform_Mid (P.Value);
      elsif Name = "amplification_fixed_point_load" then
         Got := B.Amplification_Fixed_Point_Load (P);
         Plain := B.Amplification_Fixed_Point_Load (P.Value);
      elsif Name = "deflection_amplification_uniform_load" then
         Got := B.Deflection_Amplification_Uniform_Load (P);
         Plain := B.Deflection_Amplification_Uniform_Load (P.Value);
      elsif Name = "deflection_amplification_point_load" then
         Got := B.Deflection_Amplification_Point_Load (P);
         Plain := B.Deflection_Amplification_Point_Load (P.Value);
      elsif Name = "deflection_amplification_fixed_uniform_load" then
         Got := B.Deflection_Amplification_Fixed_Uniform_Load (P);
         Plain := B.Deflection_Amplification_Fixed_Uniform_Load (P.Value);
      else
         Got := B.Deflection_Amplification_Fixed_Point_Load (P);
         Plain := B.Deflection_Amplification_Fixed_Point_Load (P.Value);
      end if;
      Check (B.U.Value (Got) = Plain.Value, Name & ": value bits");
      Check (Near (Got.Gradient (1), Grad), Name & ": gradient");
      Check (Near (Got.Std_Dev, Want),
             Name & ": std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
   end Beam_Row;

   function Is_Johnson (Name : String) return Boolean
   is (Name in "johnson_transition" | "johnson_stress" | "rankine_stress"
              | "tangent_modulus" | "tangent_modulus_stress");

   --  One row of the Johnson package: value bits against the plain call,
   --  gradient and std_dev against the reference.
   procedure Johnson_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      N    : constant Positive :=
        (if Name = "johnson_transition" then 2
         elsif Name in "johnson_stress" | "rankine_stress" then 3 else 4);
      Link : constant Boolean := Field (Line, 4) = "linked";
      Corr : constant J.U.Matrix :=
        (if Link then [1 .. N => [1 .. N => 1.0]] else J.U.Identity (N));
      M    : array (1 .. 4) of J.U.Measured := [others => (1.0, 0.0)];
      Got  : J.U.Output (N);
      Plain : J.Result;
      Want : constant Real := Item (Field (Line, 6), 1);
   begin
      for K in 1 .. N loop
         M (K) := (Item (Field (Line, 2), K), Item (Field (Line, 3), K));
      end loop;
      if Name = "johnson_transition" then
         Got := J.Johnson_Transition (M (1), M (2), Corr);
         Plain := J.Johnson_Transition (M (1).Value, M (2).Value);
      elsif Name = "johnson_stress" then
         Got := J.Johnson_Stress (M (1), M (2), M (3), Corr);
         Plain := J.Johnson_Stress (M (1).Value, M (2).Value, M (3).Value);
      elsif Name = "rankine_stress" then
         Got := J.Rankine_Stress (M (1), M (2), M (3), Corr);
         Plain := J.Rankine_Stress (M (1).Value, M (2).Value, M (3).Value);
      elsif Name = "tangent_modulus" then
         Got := J.Tangent_Modulus (M (1), M (2), M (3), M (4), Corr);
         Plain :=
           J.Tangent_Modulus
             (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
      else
         Got := J.Tangent_Modulus_Stress (M (1), M (2), M (3), M (4), Corr);
         Plain :=
           J.Tangent_Modulus_Stress
             (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
      end if;
      Check (J.U.Value (Got) = Plain.Value, Name & ": value bits");
      for K in 1 .. N loop
         Check
           (Near (Got.Gradient (K), Item (Field (Line, 5), K)),
            Name & ": gradient" & K'Image & Got.Gradient (K)'Image);
      end loop;
      declare
         Scale : Real := 0.0;
      begin
         for K in 1 .. N loop
            Scale := Scale + abs (Got.Gradient (K) * M (K).Std_Dev);
         end loop;
         Check (abs (Got.Std_Dev - Want) <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
                Name & ": std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
      end;
   end Johnson_Row;

   function Is_Ltb (Name : String) return Boolean
   is (Name in "ltb_moment" | "ltb_length" | "ltb_moment_monosymmetric");

   --  One row of the lateral-torsional buckling package.
   procedure Ltb_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      N    : constant Positive :=
        (if Name = "ltb_moment" then 8
         elsif Name = "ltb_length" then 6 else 7);
      Link : constant Boolean := Field (Line, 4) = "linked";
      Corr : constant T.U.Matrix :=
        (if Link then [1 .. N => [1 .. N => 1.0]] else T.U.Identity (N));
      M    : array (1 .. 8) of T.U.Measured := [others => (1.0, 0.0)];
      Got  : T.U.Output (N);
      Plain : T.Result;
      Want : constant Real := Item (Field (Line, 6), 1);
   begin
      for K in 1 .. N loop
         M (K) := (Item (Field (Line, 2), K), Item (Field (Line, 3), K));
      end loop;
      if Name = "ltb_moment" then
         Got := T.Ltb_Moment
           (M (1), M (2), M (3), M (4), M (5), M (6), M (7), M (8), Corr);
         Plain := T.Ltb_Moment
           (M (1).Value, M (2).Value, M (3).Value, M (4).Value, M (5).Value,
            M (6).Value, M (7).Value, M (8).Value);
      elsif Name = "ltb_length" then
         Got := T.Ltb_Length
           (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
         Plain := T.Ltb_Length
           (M (1).Value, M (2).Value, M (3).Value, M (4).Value, M (5).Value,
            M (6).Value);
      else
         Got := T.Ltb_Moment_Monosymmetric
           (M (1), M (2), M (3), M (4), M (5), M (6), M (7), Corr);
         Plain := T.Ltb_Moment_Monosymmetric
           (M (1).Value, M (2).Value, M (3).Value, M (4).Value, M (5).Value,
            M (6).Value, M (7).Value);
      end if;
      Check (T.U.Value (Got) = Plain.Value, Name & ": value bits");
      for K in 1 .. N loop
         Check
           (Near (Got.Gradient (K), Item (Field (Line, 5), K)),
            Name & ": gradient" & K'Image & Got.Gradient (K)'Image);
      end loop;
      declare
         Scale : Real := 0.0;
      begin
         for K in 1 .. N loop
            Scale := Scale + abs (Got.Gradient (K) * M (K).Std_Dev);
         end loop;
         Check (abs (Got.Std_Dev - Want) <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
                Name & ": std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
      end;
   end Ltb_Row;

   --  One row of the torsional package: value bits against the plain call,
   --  gradient and std_dev against the reference.
   procedure Torsional_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      N    : constant Positive :=
        (if Name in "torsional_load" | "flexural_torsional_load" then 6 else 3);
      Link : constant Boolean := Field (Line, 4) = "linked";
      Corr : constant TO.U.Matrix :=
        (if Link then [1 .. N => [1 .. N => 1.0]] else TO.U.Identity (N));
      M    : array (1 .. 6) of TO.U.Measured := [others => (1.0, 0.0)];
      Got  : TO.U.Output (N);
      Plain : TO.Result;
      Want : constant Real := Item (Field (Line, 6), 1);
   begin
      for K in 1 .. N loop
         M (K) := (Item (Field (Line, 2), K), Item (Field (Line, 3), K));
      end loop;
      if Name = "torsional_load" then
         Got := TO.Torsional_Load (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
         Plain := TO.Torsional_Load
           (M (1).Value, M (2).Value, M (3).Value, M (4).Value, M (5).Value,
            M (6).Value);
      elsif Name = "flexural_torsional_load" then
         Got := TO.Flexural_Torsional_Load
           (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
         Plain := TO.Flexural_Torsional_Load
           (M (1).Value, M (2).Value, M (3).Value, M (4).Value, M (5).Value,
            M (6).Value);
      else
         Got := TO.Flexural_Torsional_Symmetric (M (1), M (2), M (3), Corr);
         Plain := TO.Flexural_Torsional_Symmetric
           (M (1).Value, M (2).Value, M (3).Value);
      end if;
      Check (TO.U.Value (Got) = Plain.Value, Name & ": value bits");
      for K in 1 .. N loop
         Check (Near (Got.Gradient (K), Item (Field (Line, 5), K)),
                Name & ": gradient" & K'Image);
      end loop;
      declare
         Scale : Real := 0.0;
      begin
         for K in 1 .. N loop
            Scale := Scale + abs (Got.Gradient (K) * M (K).Std_Dev);
         end loop;
         Check (abs (Got.Std_Dev - Want) <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
                Name & ": std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
      end;
   end Torsional_Row;

   --  One row of the end-moment factor: value bits against the plain call,
   --  gradient and std_dev against the reference.
   procedure End_Moments_Row (Line : String) is
      Link : constant Boolean := Field (Line, 4) = "linked";
      Corr : constant B.U.Matrix :=
        (if Link then Linked_B (2) else B.U.Identity (2));
      P    : constant B.U.Measured :=
        (Item (Field (Line, 2), 1), Item (Field (Line, 3), 1));
      Beta : constant B.U.Measured :=
        (Item (Field (Line, 2), 2), Item (Field (Line, 3), 2));
      Got  : constant B.U.Output := B.Amplification_End_Moments (P, Beta, Corr);
      Plain : constant B.Result :=
        B.Amplification_End_Moments (P.Value, Beta.Value);
      Want : constant Real := Item (Field (Line, 6), 1);
      Scale : constant Real :=
        abs (Got.Gradient (1) * P.Std_Dev) + abs (Got.Gradient (2) * Beta.Std_Dev);
   begin
      Check (B.U.Value (Got) = Plain.Value, "end_moments: value bits");
      for K in 1 .. 2 loop
         Check (Near (Got.Gradient (K), Item (Field (Line, 5), K)),
                "end_moments: gradient" & K'Image);
      end loop;
      Check (abs (Got.Std_Dev - Want) <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
             "end_moments: std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
   end End_Moments_Row;

   --  One row of the foundation load: value bits against the plain call,
   --  gradient and std_dev against the reference; the mode of a smooth row
   --  has the bits of the plain mode and no std_dev.
   procedure Foundation_Row (Line : String) is
      Link : constant Boolean := Field (Line, 4) = "linked";
      Corr : constant E.U.Matrix :=
        (if Link then Linked (4) else E.U.Identity (4));
      M    : array (1 .. 4) of E.U.Measured;
   begin
      for K in 1 .. 4 loop
         M (K) := (Item (Field (Line, 2), K), Item (Field (Line, 3), K));
      end loop;
      declare
         Got   : constant E.Foundation_Output :=
           E.Euler_Load_Foundation (M (1), M (2), M (3), M (4), Corr);
         Plain : constant E.Result :=
           E.Euler_Load_Foundation
             (M (1).Value, M (2).Value, M (3).Value, M (4).Value);
         Want  : constant Real := Item (Field (Line, 6), 1);
         Scale : Real := 0.0;
      begin
         Check (E.U.Value (Got.Load) = Plain.Value, "foundation: value bits");
         Check (E.U.Value (Got.Mode) = Plain.Waves, "foundation: mode bits");
         for K in 1 .. 4 loop
            Check (Near (Got.Load.Gradient (K), Item (Field (Line, 5), K)),
                   "foundation: gradient" & K'Image);
            Scale := Scale + abs (Got.Load.Gradient (K) * M (K).Std_Dev);
         end loop;
         Check (abs (Got.Load.Std_Dev - Want)
                <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
                "foundation: std_dev " & Got.Load.Std_Dev'Image
                & " want " & Want'Image);
      end;
   end Foundation_Row;

   --  The reference table has no row of the alignment functions. Each form
   --  is checked against the plain call: value bits, and the gradient
   --  against a central difference of the plain call, with a correlated
   --  std_dev, a near-limit note and a refused input.
   type Align_Kind is (Kb, Ks, Gb_Kind, Gs);

   function Plain_Align (K : Align_Kind; A, B : Real) return AL.Result
   is (case K is
         when Kb      => AL.K_Braced (A, B),
         when Ks      => AL.K_Sway (A, B),
         when Gb_Kind => AL.G_For_K_Braced (A, B),
         when Gs      => AL.G_For_K_Sway (A, B));

   function Form_Align
     (K : Align_Kind; A, B : AL.U.Measured; Corr : AL.U.Matrix)
      return AL.U.Output
   is (case K is
         when Kb      => AL.K_Braced (A, B, Corr),
         when Ks      => AL.K_Sway (A, B, Corr),
         when Gb_Kind => AL.G_For_K_Braced (A, B, Corr),
         when Gs      => AL.G_For_K_Sway (A, B, Corr));

   procedure Align_Case (K : Align_Kind; A, B : Real) is
      Tag   : constant String := K'Image & A'Image & B'Image;
      Got   : constant AL.U.Output :=
        Form_Align
          (K, (A, 0.001 * A), (B, 0.002 * B), [[1.0, 0.5], [0.5, 1.0]]);
      Plain : constant AL.Result := Plain_Align (K, A, B);
      Ha    : constant Real := 1.0E-6 * A;
      Hb    : constant Real := 1.0E-6 * B;
      Da    : constant Real :=
        (Plain_Align (K, A + Ha, B).Value - Plain_Align (K, A - Ha, B).Value)
        / (2.0 * Ha);
      Db    : constant Real :=
        (Plain_Align (K, A, B + Hb).Value - Plain_Align (K, A, B - Hb).Value)
        / (2.0 * Hb);
   begin
      Check (AL.U.Value (Got) = Plain.Value, Tag & ": value bits");
      Check (abs (Got.Gradient (1) - Da) <= 1.0E-5 * abs Da + 1.0E-9,
             Tag & ": gradient 1" & Got.Gradient (1)'Image & Da'Image);
      Check (abs (Got.Gradient (2) - Db) <= 1.0E-5 * abs Db + 1.0E-9,
             Tag & ": gradient 2" & Got.Gradient (2)'Image & Db'Image);
      Check (Got.Std_Dev > 0.0, Tag & ": std_dev");
   end Align_Case;

   --  One row of the plate functions with a single output.
   procedure Plate_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      N    : constant Positive := (if Name = "plate_critical_stress" then 5 else 2);
      Link : constant Boolean := Field (Line, 4) = "linked";
      Corr : constant PL.U.Matrix :=
        (if Link then [1 .. N => [1 .. N => 1.0]] else PL.U.Identity (N));
      M    : array (1 .. 5) of PL.U.Measured := [others => (1.0, 0.0)];
      Got  : PL.U.Output (N);
      Plain : PL.Result;
      Want : constant Real := Item (Field (Line, 6), 1);
   begin
      for K in 1 .. N loop
         M (K) := (Item (Field (Line, 2), K), Item (Field (Line, 3), K));
      end loop;
      if Name = "plate_critical_stress" then
         Got := PL.Plate_Critical_Stress (M (1), M (2), M (3), M (4), M (5), Corr);
         Plain := PL.Plate_Critical_Stress
           (M (1).Value, M (2).Value, M (3).Value, M (4).Value, M (5).Value);
      else
         Got := PL.Plate_K_Compression_Free_Edge (M (1), M (2), Corr);
         Plain := PL.Plate_K_Compression_Free_Edge (M (1).Value, M (2).Value);
      end if;
      Check (PL.U.Value (Got) = Plain.Value, Name & ": value bits");
      for K in 1 .. N loop
         Check (Near (Got.Gradient (K), Item (Field (Line, 5), K)),
                Name & ": gradient" & K'Image);
      end loop;
      declare
         Scale : Real := 0.0;
      begin
         for K in 1 .. N loop
            Scale := Scale + abs (Got.Gradient (K) * M (K).Std_Dev);
         end loop;
         Check (abs (Got.Std_Dev - Want) <= 1.0E-9 * abs Want + 1.0E-7 * Scale,
                Name & ": std_dev " & Got.Std_Dev'Image & " want " & Want'Image);
      end;
   end Plate_Row;

   --  One row of the plate functions with the outputs K and M.
   procedure Plate_Pair_Row (Line : String) is
      Name  : constant String := Field (Line, 1);
      N     : constant Positive := (if Name = "plate_k_biaxial" then 2 else 1);
      Link  : constant Boolean := Field (Line, 4) = "linked";
      Corr  : constant PL.U.Matrix :=
        (if Link then [1 .. N => [1 .. N => 1.0]] else PL.U.Identity (N));
      M     : array (1 .. 2) of PL.U.Measured := [others => (1.0, 0.0)];
      Got   : PL.K_Output (N);
      Plain : PL.Pair_Result;
      Want  : constant Real := Item (Field (Line, 6), 1);
   begin
      for K in 1 .. N loop
         M (K) := (Item (Field (Line, 2), K), Item (Field (Line, 3), K));
      end loop;
      if Name = "plate_k_biaxial" then
         Got := PL.Plate_K_Biaxial (M (1), M (2), Corr);
         Plain := PL.Plate_K_Biaxial (M (1).Value, M (2).Value);
      elsif Name = "plate_k_compression" then
         Got := PL.Plate_K_Compression (M (1), Corr);
         Plain := PL.Plate_K_Compression (M (1).Value);
      else
         Got := PL.Plate_K_Compression_Clamped (M (1), Corr);
         Plain := PL.Plate_K_Compression_Clamped (M (1).Value);
      end if;
      Check (PL.U.Value (Got.K) = Plain.K, Name & ": k value bits");
      Check (PL.U.Value (Got.M) = Plain.M, Name & ": m value bits");
      Check (Got.M.Std_Dev = 0.0, Name & ": m std_dev 0");
      for K in 1 .. N loop
         Check (Near (Got.K.Gradient (K), Item (Field (Line, 5), K)),
                Name & ": gradient" & K'Image);
      end loop;
      Check (abs (Got.K.Std_Dev - Want) <= 1.0E-9 * abs Want,
             Name & ": std_dev " & Got.K.Std_Dev'Image & Want'Image);
   end Plate_Pair_Row;

   File  : Ada.Text_IO.File_Type;
   Plate_Rows : Natural := 0;
   Pair_Rows : Natural := 0;
   Tors_Rows : Natural := 0;
   Ltb_Rows : Natural := 0;
   Johnson_Rows : Natural := 0;
   Rows  : Natural := 0;
   Beam_Rows : Natural := 0;
   End_Rows : Natural := 0;
   Found_Rows : Natural := 0;
begin
   --  Plain literals compile without a qualified expression.
   declare
      A : constant E.Result := E.Euler_Load (200000.0, 8.0, 4.0);
      B : constant E.Result := E.Euler_Stress (200000.0, 100.0);
      C : constant E.Result := E.Euler_Slenderness (200000.0, 100.0);
   begin
      Check (A.Success and then B.Success and then C.Success, "plain literals");
   end;

   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Command_Line.Argument (1));
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         Name : constant String := (if Line'Length > 0 then Field (Line, 1) else "");
      begin
         if Name in "euler_load" | "euler_stress" | "euler_slenderness" then
            Row (Line);
            Rows := Rows + 1;
         elsif Is_Johnson (Name) then
            Johnson_Row (Line);
            Johnson_Rows := Johnson_Rows + 1;
         elsif Is_Ltb (Name) then
            Ltb_Row (Line);
            Ltb_Rows := Ltb_Rows + 1;
         elsif Name in "torsional_load" | "flexural_torsional_symmetric"
           | "flexural_torsional_load"
         then
            Torsional_Row (Line);
            Tors_Rows := Tors_Rows + 1;
         elsif Name in "plate_critical_stress" | "plate_k_compression_free_edge" then
            Plate_Row (Line);
            Plate_Rows := Plate_Rows + 1;
         elsif Name in "plate_k_compression" | "plate_k_biaxial"
           | "plate_k_compression_clamped"
         then
            Plate_Pair_Row (Line);
            Pair_Rows := Pair_Rows + 1;
         elsif Name = "euler_load_foundation" then
            Foundation_Row (Line);
            Found_Rows := Found_Rows + 1;
         elsif Name = "amplification_end_moments" then
            End_Moments_Row (Line);
            End_Rows := End_Rows + 1;
         elsif Is_Beam (Name) then
            Beam_Row (Line);
            Beam_Rows := Beam_Rows + 1;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Check (Rows = 18, "reference rows read");
   Check (Plate_Rows = 8, "plate reference rows read");
   declare
      O : constant PL.U.Output :=
        PL.Plate_K_Compression_Free_Edge ((20.0, 0.0), (0.49, 0.01));
   begin
      Check (PL.U.Image (O.Note) = "near_limit: nu", "plate near_limit nu");
   end;
   Check (Pair_Rows = 12, "plate k reference rows read");
   declare
      --  Seam: alpha = sqrt (2) is the crossing of the modes 1 and 2.
      Seam   : constant PL.K_Output :=
        PL.Plate_K_Compression ((1.414_213_562_373_095, 0.01));
      Bi     : constant PL.K_Output :=
        PL.Plate_K_Biaxial ((1.414_213_562_373_095, 0.01), (0.0, 0.0));
      Near_A : constant PL.K_Output :=
        PL.Plate_K_Compression ((0.005, 0.01));
      Fine   : constant PL.K_Output :=
        PL.Plate_K_Compression_Clamped ((2.0, 0.0002));
      Raised : Boolean := False;
      Value  : Real;
   begin
      Check (PL.U.Image (Seam.K.Note) = "near_limit: alpha", "plate seam k");
      Check (PL.U.Image (Seam.M.Note) (1 .. 12) = "unavailable:", "plate seam m");
      Check (PL.U.Image (Bi.K.Note) = "near_limit: alpha", "biaxial seam k");
      Check (PL.U.Image (Bi.M.Note) (1 .. 12) = "unavailable:", "biaxial seam m");
      Check (PL.U.Image (Near_A.K.Note) = "near_limit: alpha", "near limit");
      Check (PL.U.Image (Fine.K.Note) = "", "clamped no note");
      begin
         Value := PL.U.Value (Seam.M);
      exception
         when PL.U.Unavailable_Output =>
            Raised := True;
      end;
      Check (Raised and then Value = Value, "plate seam m read raises");
      Raised := False;
      begin
         Value := PL.Plate_K_Compression ((-1.0, 0.0)).K.Plain;
      exception
         when PL.U.Invalid_Input =>
            Raised := True;
      end;
      Check (Raised, "plate refused alpha raises");
      Raised := False;
      begin
         Value := PL.Plate_K_Biaxial ((1.0, 0.0), (3.0, 0.0)).K.Plain;
      exception
         when PL.U.Invalid_Input =>
            Raised := True;
      end;
      Check (Raised, "biaxial refused phi raises");
      Raised := False;
      begin
         Value := PL.Plate_K_Compression_Clamped ((0.0, 0.0)).K.Plain;
      exception
         when PL.U.Invalid_Input =>
            Raised := True;
      end;
      Check (Raised, "clamped refused alpha raises");
   end;
   --  stability_functions: slope against a central difference of the plain
   --  call (series branch p = 0.2, direct branch p = 1.5), bits, near_limit
   --  and a refused input.
   declare
      procedure Slope_Case (Pv : Real) is
         Hh   : constant Real := 1.0E-5;
         Got  : constant AL.Pair_Output := AL.Stability_Functions ((Pv, 0.01));
         Up   : constant AL.Pair_Result := AL.Stability_Functions (Pv + Hh);
         Down : constant AL.Pair_Result := AL.Stability_Functions (Pv - Hh);
         Pl   : constant AL.Pair_Result := AL.Stability_Functions (Pv);
         D1   : constant Real := (Up.Value (1) - Down.Value (1)) / (2.0 * Hh);
         D2   : constant Real := (Up.Value (2) - Down.Value (2)) / (2.0 * Hh);
      begin
         Check (AL.U.Value (Got.First) = Pl.Value (1), "stability fn bits 1");
         Check (AL.U.Value (Got.Second) = Pl.Value (2), "stability fn bits 2");
         Check (abs (Got.First.Gradient (1) - D1) <= 1.0E-5 * abs D1,
                "stability fn slope 1" & Pv'Image);
         Check (abs (Got.Second.Gradient (1) - D2) <= 1.0E-5 * abs D2,
                "stability fn slope 2" & Pv'Image);
      end Slope_Case;
   begin
      Slope_Case (0.2);
      Slope_Case (1.5);
   end;
   declare
      Edge   : constant AL.Pair_Output :=
        AL.Stability_Functions ((3.99, 0.01));
      Raised : Boolean := False;
      Dummy  : Real;
   begin
      Check (AL.U.Image (Edge.First.Note) = "near_limit: p",
             "stability fn near_limit");
      begin
         Dummy := AL.Stability_Functions ((4.0, 0.0)).First.Plain;
      exception
         when AL.U.Invalid_Input =>
            Raised := True;
      end;
      Check (Raised and then Dummy = Dummy, "stability fn refused p raises");
   end;
   Check (Tors_Rows = 12, "torsional reference rows read");
   --  Seam (h = 1, py = pz) and near_limit of the torsional functions.
   declare
      Seam : constant TO.U.Output :=
        TO.Flexural_Torsional_Symmetric ((100.0, 1.0), (100.0, 1.0), (1.0, 0.0));
      Lost : constant TO.U.Output :=
        TO.Flexural_Torsional_Symmetric ((100.0, 1.0), (100.0, 1.0), (1.0, 0.01));
      Near : constant TO.U.Output :=
        TO.Torsional_Load
          ((2.0E5, 0.0), (8.0E4, 0.0), (1.0E4, 0.0), (1.0E10, 6.0E9),
           (3000.0, 0.0), (50.0, 0.0));
   begin
      Check (TO.U.Image (Seam.Note) = "near_limit: py", "torsional seam note");
      Check (Lost.Note.Kind = TO.U.Unavailable, "torsional seam with h std_dev");
      Check (TO.U.Image (Near.Note) = "near_limit: cw", "torsional near_limit cw");
   end;
   --  Flexural-torsional load: decoupled tie, near r0 limit, refused input.
   declare
      Tie  : constant TO.U.Output :=
        TO.Flexural_Torsional_Load
          ((100.0, 1.0), (100.0, 1.0), (200.0, 0.0), (0.0, 0.0), (0.0, 0.0),
           (10.0, 0.0));
      Near : constant TO.U.Output :=
        TO.Flexural_Torsional_Load
          ((100.0, 0.0), (150.0, 0.0), (200.0, 0.0), (6.0, 0.0), (0.0, 0.0),
           (6.5, 0.4));
      Bad  : TO.U.Output (6);
   begin
      Check (TO.U.Image (Tie.Note) = "near_limit: px", "load tie note");
      Check (TO.U.Image (Near.Note) = "near_limit: r0", "load r0 note");
      Bad := TO.Flexural_Torsional_Load
          ((100.0, 0.0), (150.0, 0.0), (200.0, 0.0), (9.0, 0.0), (0.0, 0.0),
           (5.0, 0.0));
      Check (False, "load refused input raises " & Bad.Plain'Image);
   exception
      when TO.U.Invalid_Input => null;
   end;
   Check (Johnson_Rows = 26, "Johnson reference rows read");

   --  Johnson seam: slenderness within two std_dev of the transition. The
   --  formulas meet with no step, so the result is a warning, not a jump.
   declare
      Lt : constant Real :=
        H.Pi * Math.Sqrt (2.0 * 200000.0 / 250.0);
      O : J.U.Output (3);
   begin
      O := J.Johnson_Stress ((250.0, 0.0), (200000.0, 0.0), (Lt, 1.0));
      Check (J.U.Image (O.Note) = "near_limit: slenderness", "seam note");
      Check (O.Std_Dev > 0.0, "seam gives a std_dev");
   end;
   --  Near limit and the unavailable output of tangent_modulus at sigma 0.
   declare
      O : constant J.U.Output :=
        J.Rankine_Stress ((250.0, 0.0), (200000.0, 0.0), (1.0, 0.6));
      P : constant J.U.Output :=
        J.Tangent_Modulus ((200000.0, 0.0), (250.0, 0.0), (1.5, 0.0), (0.0, 1.0));
      V : Real;
   begin
      Check (J.U.Image (O.Note) = "near_limit: slenderness", "johnson near_limit");
      Check (P.Note.Kind = J.U.Unavailable, "sigma 0 with n < 2 is unavailable");
      V := J.U.Value (P);
      Check (False, "unavailable read raises " & V'Image);
   exception
      when J.U.Unavailable_Output => null;
   end;
   Check (Ltb_Rows = 14, "LTB reference rows read");
   --  LTB near limit: Cw may be 0 (closed limit), a deviation reaches below.
   declare
      O : constant T.U.Output :=
        T.Ltb_Length
          ((2.0E5, 0.0), (8.0E4, 0.0), (1.0E6, 0.0), (1.0E4, 0.0),
           (1.0E10, 6.0E9), (1.0E8, 0.0));
   begin
      Check (T.U.Image (O.Note) = "near_limit: cw", "LTB near_limit cw");
   end;
   --  Identity and linked rows: a single input has no correlation to apply.
   Check (Found_Rows = 6, "foundation reference rows read");
   Check (End_Rows = 6, "end-moment reference rows read");
   Check (Beam_Rows = 54, "beam-column reference rows read");

   --  Beam-column near limit: p + 2 std_dev reaches 1 (pinned) or 4 (fixed).
   declare
      O1 : constant B.U.Output := B.Amplification_Point_Load ((0.99, 0.01));
      O2 : constant B.U.Output :=
        B.Amplification_Fixed_Point_Load ((3.99, 0.01));
      O3 : constant B.U.Output := B.Amplification_Point_Load ((0.5, 0.01));
      O4 : constant B.U.Output :=
        B.Amplification_Uniform_Load ((0.0, 0.0));
   begin
      Check (B.U.Image (O1.Note) = "near_limit: p", "beam near_limit pinned");
      Check (B.U.Image (O2.Note) = "near_limit: p", "beam near_limit fixed");
      Check (O3.Note.Kind = B.U.None, "beam no note inside range");
      Check (O4.Std_Dev = 0.0 and then O4.Plain = 1.0, "beam p = 0");
   end;
   declare
      O : B.U.Output (1);
   begin
      O := B.Amplification_Point_Load ((1.5, 0.0));
      Check (False, "beam p out of range raises " & O.Std_Dev'Image);
   exception
      when B.U.Invalid_Input => null;
   end;

   --  End-moment seam (beta = cos (2 u)), range note and refused input.
   declare
      Seam : constant B.U.Output :=
        B.Amplification_End_Moments ((1.0 / 9.0, 0.001), (0.5, 0.0));
      Far  : constant B.U.Output :=
        B.Amplification_End_Moments ((0.5, 0.001), (0.5, 0.0));
      Edge : constant B.U.Output :=
        B.Amplification_End_Moments ((0.3, 0.0), (0.99, 0.01));
      Bad  : B.U.Output (2);
   begin
      Check (Seam.Note.Kind /= B.U.None, "end_moments seam has a note");
      Check (Far.Note.Kind = B.U.None, "end_moments no note away from seam");
      Check (B.U.Image (Edge.Note) = "near_limit: beta", "end_moments beta limit");
      Bad := B.Amplification_End_Moments ((1.5, 0.0), (0.5, 0.0));
      Check (False, "end_moments p out of range raises " & Bad.Std_Dev'Image);
   exception
      when B.U.Invalid_Input => null;
   end;

   --  Foundation: mode crossing, exact crossing, near zero and refusal.
   declare
      --  z = k_f L^4 / (pi^4 E I) = m^2 (m+1)^2 = 4 for m = 1: the loads of
      --  mode 1 and mode 2 are equal there.
      Zk    : constant Real := 4.0 * H.Pi ** 4 * 200.0 * 3.0 / 16.0;
      Cross : constant E.Foundation_Output :=
        E.Euler_Load_Foundation
          ((200.0, 0.0), (3.0, 0.0), (2.0, 0.0), (Zk, 0.01 * Zk));
      Exact : constant E.Foundation_Output :=
        E.Euler_Load_Foundation
          ((200.0, 0.0), (3.0, 0.0), (2.0, 0.0), (Zk, 0.0));
      Near0 : constant E.Foundation_Output :=
        E.Euler_Load_Foundation
          ((200.0, 0.0), (3.0, 0.0), (2.0, 0.0), (0.001, 0.001));
      Bad   : E.Foundation_Output;
   begin
      Check (E.U.Image (Cross.Load.Note) = "near_limit: k_f mode crossing",
             "foundation crossing note");
      Check (Cross.Mode.Note.Kind = E.U.Unavailable,
             "foundation crossing mode unavailable");
      Check (Exact.Load.Note.Kind = E.U.Unavailable,
             "foundation exact crossing unavailable");
      Check (E.U.Image (Near0.Load.Note) = "near_limit: k_f",
             "foundation near zero note");
      Bad := E.Euler_Load_Foundation
          ((200.0, 0.0), (3.0, 0.0), (-2.0, 0.0), (1.0, 0.0));
      Check (False, "foundation refused input raises " & Bad.Load.Plain'Image);
   exception
      when E.U.Invalid_Input => null;
   end;

   --  Alignment forms: value bits, gradient by difference, near limit, refusal.
   for Kind in Align_Kind loop
      Align_Case (Kind, (if Kind = Kb or else Kind = Ks then 1.5 elsif Kind = Gs then 1.5 else 0.75), 2.0);
      Align_Case
        (Kind,
         (if Kind = Gs then 2.0 elsif Kind = Gb_Kind then 0.9 else 4.0),
         5.0);
   end loop;
   --  The sway k exceeds 1, so g_for_k_sway takes k above 1.
   Align_Case (Gs, 1.5, 1.0);
   declare
      Near : constant AL.U.Output :=
        AL.K_Braced ((1.0, 0.6), (2.0, 0.0));
      Edge : constant AL.U.Output :=
        AL.G_For_K_Braced ((0.8, 0.2), (1.0, 0.0));
      Bad  : AL.U.Output (2);
   begin
      Check (AL.U.Image (Near.Note) = "near_limit: ga", "k_braced near ga");
      Check (AL.U.Image (Edge.Note) = "near_limit: k", "g_for_k_braced near k");
      Bad := AL.K_Sway ((-1.0, 0.0), (2.0, 0.0));
      Check (False, "k_sway refused input raises " & Bad.Plain'Image);
   exception
      when AL.U.Invalid_Input => null;
   end;
   declare
      Bad : AL.U.Output (2);
   begin
      Bad := AL.G_For_K_Sway ((0.5, 0.0), (1.0, 0.0));
      Check (False, "g_for_k_sway refused input raises " & Bad.Plain'Image);
   exception
      when AL.U.Invalid_Input => null;
   end;

   --  Near limit: a result and a note that names the input, no exception.
   declare
      O : constant E.U.Output :=
        E.Euler_Load ((1.0, 0.6), (1.0, 0.0), (10.0, 0.0));
   begin
      Check (O.Note.Kind = E.U.Near_Limit, "near_limit kind");
      Check (E.U.Image (O.Note) = "near_limit: e", "near_limit image");
      Check (O.Std_Dev > 0.0, "near_limit gives a result");
   end;

   --  Exact inputs give std_dev 0 and no note.
   declare
      O : constant E.U.Output :=
        E.Euler_Stress (E.U.Exact (7.0), E.U.Exact (3.0));
   begin
      Check (O.Std_Dev = 0.0 and then O.Note.Kind = E.U.None, "exact");
   end;

   --  Unavailable output: reading the value raises, the note gives a reason.
   declare
      O : constant E.U.Output :=
        (Count => 1, Plain => 1.0, Std_Dev => 0.0, Gradient => [1.0],
         Note => E.U.Unavailable_Note ("jump"));
      V : Real;
   begin
      V := E.U.Value (O);
      Check (False, "unavailable read raises " & V'Image);
   exception
      when E.U.Unavailable_Output => null;
   end;

   --  Invalid input names the reason.
   for Case_No in 1 .. 3 loop
      declare
         Sd : constant Real :=
           (case Case_No is
              when 1 => -1.0,
              when 2 => H.Infinity,
              when others => H.Nan);
         O  : E.U.Output (2);
      begin
         O := E.Euler_Stress ((7.0, Sd), (3.0, 0.0));
         Check (False, "invalid std_dev raises " & O.Std_Dev'Image);
      exception
         when X : E.U.Invalid_Input =>
            Check
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (X), "std_dev") > 0,
               "reason names std_dev");
      end;
   end loop;
   declare
      O : E.U.Output (2);
   begin
      O := E.Euler_Stress ((-5.0, 0.0), (3.0, 0.0));
      Check (False, "nominal outside range raises " & O.Std_Dev'Image);
   exception
      when E.U.Invalid_Input => null;
   end;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("UNCERTAIN OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_Check;
