with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Stability.Euler;
with Ricemath_Stability.Float_Helpers;

--  Checks the uncertain overloads of the Euler functions against the rows of
--  tests/data/uncertain_reference.tsv (argument 1). Prints "UNCERTAIN OK" or
--  the first failure and exits with status 1.

procedure Uncertain_Check
  with SPARK_Mode => Off  --  Tests compare IEEE floating-point values.
is
   subtype Real is Long_Float;
   package E is new Ricemath_Stability.Euler (Real);
   package H is new Ricemath_Stability.Float_Helpers (Real);
   use type E.U.Note_Kind;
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

   File  : Ada.Text_IO.File_Type;
   Rows  : Natural := 0;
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
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Check (Rows = 18, "reference rows read");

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
