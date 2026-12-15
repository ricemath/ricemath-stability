with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
use AUnit.Test_Cases.Registration;
with Doc_Example;

package body Doc_Tests
  with SPARK_Mode => Off  --  The tests read text files.
is
   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);

   Page     : constant String := "docs/ada.md";
   Source   : constant String := "ada/examples/doc_example.adb";
   Out_Mark : constant String :=
     "<!-- expected output of ada/examples/doc_example.adb -->";

   --  The packages with public functions, each name ended by a comma.
   Packages : constant String :=
     "euler,secant,johnson,alignment,ltb,plate,torsional,beamcolumn,";

   function Read (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Has_Line (V : Lines.Vector; Text : String) return Boolean is
   begin
      for Line of V loop
         if Line = Text then
            return True;
         end if;
      end loop;
      return False;
   end Has_Line;

   --  The lines of the first fenced block that follows the line Before.
   function Block
     (V : Lines.Vector; Before, Fence : String) return Lines.Vector
   is
      Result : Lines.Vector;
      Seen   : Boolean := False;
      Inside : Boolean := False;
   begin
      for Line of V loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Seen and then Line = Fence then
            Inside := True;
         elsif Line = Before then
            Seen := True;
         end if;
      end loop;
      return Result;
   end Block;

   function Split (Text : String) return Lines.Vector is
      Result : Lines.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   --  Fail with the number of the first line that differs.
   procedure Compare (Expected, Actual : Lines.Vector; What : String) is
      Common : constant Natural :=
        Natural'Min (Natural (Expected.Length), Natural (Actual.Length));
   begin
      for I in 1 .. Common loop
         Assert
           (Expected (I) = Actual (I),
            What & ", line" & I'Image & ": page has '" & Expected (I)
            & "' but the program has '" & Actual (I) & "'");
      end loop;
      Assert
        (Expected.Length = Actual.Length,
         What & ": the page has" & Expected.Length'Image
         & " lines and the program has" & Actual.Length'Image);
   end Compare;

   --  Each public function of the eight packages has a section.
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc   : constant Lines.Vector := Read (Page);
      Found : Natural := 0;
      Head  : constant String := "   function ";
      First : Positive := Packages'First;
   begin
      for Last in Packages'Range loop
         if Packages (Last) = ',' then
            declare
               Spec : constant Lines.Vector :=
                 Read
                   ("ada/src/ricemath_stability-"
                    & Packages (First .. Last - 1) & ".ads");
            begin
               First := Last + 1;
               Check_Spec (Spec, Doc, Found);
            end;
         end if;
      end loop;
      Assert (Found = 40, "expected 40 public functions, found" & Found'Image);
   end Test_Functions;

   procedure Check_Spec
     (Spec, Doc : Lines.Vector; Found : in out Natural)
   is
      Head : constant String := "   function ";
   begin
      for Line of Spec loop
               if Line'Length > Head'Length
                 and then Line (Line'First .. Line'First + Head'Length - 1)
                          = Head
               then
                  declare
                     Rest : constant String :=
                       Line (Line'First + Head'Length .. Line'Last);
                     Stop : Natural := Rest'Last;
                  begin
                     for I in Rest'Range loop
                        if Rest (I) = ' ' or else Rest (I) = '(' then
                           Stop := I - 1;
                           exit;
                        end if;
                     end loop;
                     Found := Found + 1;
                     Assert
                       (Has_Line (Doc, "### " & Rest (Rest'First .. Stop)),
                        Page & " has no section for "
                        & Rest (Rest'First .. Stop));
                  end;
               end if;
            end loop;
         end;
      end loop;
      Assert (Found = 40, "expected 40 public functions, found" & Found'Image);
   end Test_Functions;

   --  The code and the output of the page equal the program.
   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines.Vector := Read (Page);
   begin
      Compare (Block (Doc, "```ada"), Read (Source), "example code");
      Compare
        (Block (Doc, "```text" & ""), Split (Doc_Example.Output),
         "example output");
   end Test_Example;

   overriding
   procedure Register_Tests (T : in out Test) is
   begin
      Register_Routine
        (T, Test_Functions'Access, "docs/ada.md names every function");
      Register_Routine
        (T, Test_Example'Access, "docs/ada.md holds the example");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Doc_Tests");
   end Name;

end Doc_Tests;
