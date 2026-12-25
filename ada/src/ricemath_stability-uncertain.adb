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

   function First (A, B : Note) return Note
   is (if A.Kind = None then B else A);

   function Limit
     (Name : String; V, Sd, Low : Real; Closed : Boolean) return Note
   is (if Sd > 0.0
         and then (if Closed then V - 2.0 * Sd < Low else V - 2.0 * Sd <= Low)
       then Near_Limit_Note (Name)
       else Clear);

   function Positive_Note
     (Names     : String;
      Xs, Us    : Vector;
      At_Closed : Natural := 0;
      Skip      : Natural := 0) return Note
   is
      Found      : Note;
      Closed     : Note;
      First_Char : Positive := Names'First;
      Last       : Natural;
   begin
      for K in 1 .. Xs'Length loop
         Last := First_Char;
         while Last <= Names'Last and then Names (Last) /= ',' loop
            Last := Last + 1;
         end loop;
         if K /= Skip then
            declare
               L : constant Note :=
                 Limit
                   (Names (First_Char .. Last - 1),
                    Xs (Xs'First + K - 1),
                    Us (Us'First + K - 1),
                    0.0,
                    K = At_Closed);
            begin
               if K = At_Closed then
                  Closed := L;
               else
                  Found := First (Found, L);
               end if;
            end;
         end if;
         First_Char := Last + 1;
      end loop;
      return First (Found, Closed);
   end Positive_Note;

   function Unavailable_Result
     (Count : Positive; Plain : Real; Reason : String) return Output
   is (Count    => Count,
       Plain    => Plain,
       Std_Dev  => 0.0,
       Gradient => [1 .. Count => 0.0],
       Note     => Unavailable_Note (Reason));

   function Finish
     (Names : String;
      Us    : Vector;
      Plain : Real;
      G     : Vector;
      Corr  : Matrix;
      N     : Note) return Output
   is
      Sd     : Real;
      Finite : Boolean := True;
   begin
      Check_Std_Dev (Names, Us);
      for K in G'Range loop
         Finite := Finite and then H.Is_Finite (G (K));
      end loop;
      Sd := (if Finite then Combine (G, Us, Corr) else H.Infinity);
      if not H.Is_Finite (Sd) then
         return
           Unavailable_Result
             (G'Length,
              Plain,
              "input gradient or propagated std_dev is not finite");
      end if;
      return
        (Count    => G'Length,
         Plain    => Plain,
         Std_Dev  => Sd,
         Gradient => G,
         Note     => N);
   end Finish;
end Ricemath_Stability.Uncertain;
