with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Stability.Float_Helpers;

package body Ricemath_Stability.Uncertain
  with SPARK_Mode => Off  --  Floating-point arithmetic uses IEEE values.
is
   package H is new Ricemath_Stability.Float_Helpers (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Make (Kind : Note_Kind; Text : String) return Note;
   function Make (Kind : Note_Kind; Text : String) return Note is
      Count  : constant Natural := Natural'Min (Text'Length, Max_Note);
      Result : Note := (Kind => Kind, Length => Count, Text => <>);
   begin
      Result.Text (1 .. Count) := Text (Text'First .. Text'First + Count - 1);
      return Result;
   end Make;

   function Near_Limit_Note (Input : String) return Note
   is (Make (Near_Limit, "near_limit: " & Input));

   function Unavailable_Note (Reason : String) return Note
   is (Make (Unavailable, "unavailable: " & Reason));

   function Image (N : Note) return String
   is (N.Text (1 .. N.Length));

   function Value (O : Output) return Real is
   begin
      if O.Note.Kind = Unavailable then
         raise Unavailable_Output with Image (O.Note);
      end if;
      return O.Plain;
   end Value;

   procedure Check_Std_Dev (Names : String; Inputs : Vector) is
      First : Positive := Names'First;
      Last  : Natural;
   begin
      for I in Inputs'Range loop
         Last := First;
         while Last <= Names'Last and then Names (Last) /= ',' loop
            Last := Last + 1;
         end loop;
         if not H.Is_Finite (Inputs (I)) or else Inputs (I) < 0.0 then
            raise Invalid_Input
              with
                "std_dev of "
                & Names (First .. Last - 1)
                & ": must be finite and not negative";
         end if;
         First := Last + 1;
      end loop;
   end Check_Std_Dev;

   function Identity (N : Positive) return Matrix is
      Result : Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop
         Result (I, I) := 1.0;
      end loop;
      return Result;
   end Identity;

   function Combine (G, U : Vector; R : Matrix) return Real is
      Sum : Real := 0.0;
   begin
      for I in 1 .. G'Length loop
         for J in 1 .. G'Length loop
            Sum :=
              Sum
              + G (G'First + I - 1)
                * G (G'First + J - 1)
                * U (U'First + I - 1)
                * U (U'First + J - 1)
                * R (R'First (1) + I - 1, R'First (2) + J - 1);
         end loop;
      end loop;
      return Math.Sqrt (Real'Max (Sum, 0.0));
   end Combine;
end Ricemath_Stability.Uncertain;
