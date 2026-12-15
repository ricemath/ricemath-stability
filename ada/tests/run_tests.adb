with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
use AUnit.Test_Cases.Registration;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Ada.Text_IO;
with Fixture_Reader;
with Replay;
with Ricemath_Stability; use Ricemath_Stability;

--  The test runner: the same tests run for Float and Long_Float.
procedure Run_Tests is

   generic
      type Real is digits <>;
   package Real_Tests is
      type Test is new AUnit.Test_Cases.Test_Case with null record;
      overriding procedure Register_Tests (T : in out Test);
      overriding function Name (T : Test) return AUnit.Message_String;
   end Real_Tests;

   package body Real_Tests is

      procedure Test_Version
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         File   : Ada.Text_IO.File_Type;
         Found  : Boolean := False;
         Prefix : constant String := "version = """;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Found and then not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > Prefix'Length
                 and then Line (Line'First .. Line'First + Prefix'Length - 1)
                   = Prefix
               then
                  Found := True;
                  Assert
                    (Line (Line'First + Prefix'Length .. Line'Last)
                     = Version & """",
                     "Version differs from Cargo.toml");
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "no version line in Cargo.toml");
      end Test_Version;

      procedure Test_Error_Text
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
      begin
         Assert (Real'Digits >= 6, "the float type has too few digits");
         Assert (Display (Invalid ("e", "must be finite"))
                 = "invalid input e: must be finite", "invalid input text");
         Assert (Display (Invalid ("", "")) = "invalid input : ",
                 "empty text");
         Assert (Display (Not_Finite_Error)
                 = "the result is not finite in the type",
                 "not finite text");
         Assert (Display (Not_Converged_Error (0))
                 = "no convergence after 0 steps", "zero steps text");
         Assert (Display (Not_Converged_Error (4_294_967_295))
                 = "no convergence after 4294967295 steps",
                 "max steps text");
      end Test_Error_Text;

      procedure Test_Fixture_Rows
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         Eps  : constant Long_Float := Long_Float (Real'Epsilon);
         F64  : constant Fixture_Reader.Table :=
           Fixture_Reader.Read_File ("tests/fixtures/cases.tsv");
         F32  : constant Fixture_Reader.Table :=
           Fixture_Reader.Read_File ("tests/fixtures/cases_f32.tsv");
      begin
         Assert (F64.Ok and then F64.Count = 656, "cases.tsv rows");
         Assert (F32.Ok and then F32.Count = 656, "cases_f32.tsv rows");
         Assert (Replay.Count (F64, "euler_load", "-") > 0, "euler rows");
         Assert (Eps > 0.0, "epsilon");
      end Test_Fixture_Rows;

      procedure Test_Bad_Row
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         Head : constant String :=
           "function" & ASCII.HT & "method" & ASCII.HT & "case" & ASCII.HT
           & "args" & ASCII.HT & "index" & ASCII.HT & "error" & ASCII.HT
           & "o" & ASCII.HT & "scale" & ASCII.HT & "k" & ASCII.HT & "x";
         Good : constant String :=
           "f" & ASCII.HT & "-" & ASCII.HT & "c" & ASCII.HT & "1,nan"
           & ASCII.HT & "0" & ASCII.HT & "-" & ASCII.HT & "-inf" & ASCII.HT
           & "1" & ASCII.HT & "16" & ASCII.HT & "-";
         Bad  : constant String := "f" & ASCII.HT & "-";
         Ok   : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse ("# c" & ASCII.LF & Head & ASCII.LF & Good
                                 & ASCII.LF);
         Err  : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse ("# c" & ASCII.LF & Head & ASCII.LF & Good
                                 & ASCII.LF & Bad & ASCII.LF);
      begin
         Assert (Ok.Ok and then Ok.Count = 1, "one good row");
         Assert (Ok.Rows (1).Arg_Count = 2, "two args");
         Assert (Ok.Rows (1).Args (2) /= Ok.Rows (1).Args (2), "nan arg");
         Assert (Ok.Rows (1).O < 0.0
                 and then Ok.Rows (1).O + 1.0 = Ok.Rows (1).O, "-inf");
         Assert (not Err.Ok and then Err.Line = 4, "bad row names line 4");
      end Test_Bad_Row;

      procedure Test_Replay_Rules
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         R : Fixture_Reader.Row;
      begin
         R.O := 1.0;
         R.Scale := 1.0;
         R.K := 16.0;
         Assert (Replay.Passes (R, 1.0, 1.0E-3), "equal passes");
         Assert (Replay.Passes (R, 1.0 + 1.0E-3, 1.0E-3), "in bound");
         Assert (not Replay.Passes (R, 1.1, 1.0E-3), "out of bound");
         R.Has_X := True;
         R.X := 2.0;
         Assert (not Replay.Passes (R, 1.0, 1.0E-3), "route X fails");
      end Test_Replay_Rules;

      overriding procedure Register_Tests (T : in out Test) is
      begin
         Register_Routine
           (T, Test_Fixture_Rows'Unrestricted_Access, "Fixture row counts");
         Register_Routine
           (T, Test_Bad_Row'Unrestricted_Access, "Bad row names the line");
         Register_Routine
           (T, Test_Replay_Rules'Unrestricted_Access, "Replay rules");
         Register_Routine
           (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
         Register_Routine
           (T, Test_Error_Text'Unrestricted_Access, "Error texts");
      end Register_Tests;

      overriding function Name (T : Test) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Real tests");
      end Name;

   end Real_Tests;

   package Float_Tests is new Real_Tests (Float);
   package Long_Tests is new Real_Tests (Long_Float);

   Float_Case : aliased Float_Tests.Test;
   Long_Case  : aliased Long_Tests.Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Float_Case'Access);
      Result.Add_Test (Long_Case'Access);
      return Result;
   end Suite;

   use type AUnit.Status;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
