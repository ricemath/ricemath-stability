with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
use AUnit.Test_Cases.Registration;
with Ada.Text_IO;
with Euler_Tests;
with Secant_Tests;
with Alignment_Tests;
with Beamcolumn_Tests;
with Johnson_Tests;
with Plate_Tests;
with Ricemath_Stability.Float_Helpers;

package body Replay
  with SPARK_Mode => Off  --  Replay compares IEEE floating-point results.
is
   use type Fixture_Reader.Row_Array_Access;

   function Passes (R : Fixture_Reader.Row; Y, Eps : Long_Float) return Boolean
   is
      Bound : constant Long_Float := R.K * Eps * R.Scale;
   begin
      if Y /= Y or else abs (Y - R.O) > Bound then
         return False;
      end if;
      return not R.Has_X or else abs (Y - R.X) <= Bound + abs (R.X - R.O);
   end Passes;

   function Count
     (T : Fixture_Reader.Table; Name, Method : String) return Natural
   is
      N : Natural := 0;
   begin
      for I in 1 .. T.Count loop
         if Fixture_Reader.Name_Of (T.Rows (I)) = Name
           and then Fixture_Reader.Method_Of (T.Rows (I)) = Method
         then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count;

   function Error_Matches
     (Want : String; Got : Ricemath_Stability.Error) return Boolean
   is
      use Ricemath_Stability;
      Prefix : constant String := "InvalidInput:";
   begin
      case Got.Kind is
         when Invalid_Input =>
            return Want = Prefix & Got.Name (1 .. Got.Name_Length);

         when Not_Finite    =>
            return Want = "NotFinite";

         when Not_Converged =>
            return Want = "NotConverged";
      end case;
   end Error_Matches;

   package body For_Real is
      function Check
        (R : Fixture_Reader.Row; Got : Result; Stats : in out Report)
         return Boolean
      is
         Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      begin
         if Fixture_Reader.Error_Of (R) /= "-" then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            return
              not Got.Success
              and then Error_Matches (Fixture_Reader.Error_Of (R), Got.Fault);
         end if;
         if not Got.Success or else R.Index >= Got.Length then
            return False;
         end if;
         declare
            Y        : constant Long_Float :=
              Long_Float (Got.Items (R.Index + 1));
            Distance : constant Long_Float := abs (Y - R.O) / (Eps * R.Scale);
         begin
            if R.Has_X then
               Stats.X_Rows := Stats.X_Rows + 1;
            end if;
            if Distance > Stats.Worst then
               Stats.Worst := Distance;
            end if;
            return Passes (R, Y, Eps);
         end;
      end Check;

      function Run
        (T            : Fixture_Reader.Table;
         Name, Method : String;
         Evaluate     :
           not null access function (R : Fixture_Reader.Row) return Result)
         return Report
      is
         Stats : Report;
      begin
         if not T.Ok or else T.Rows = null then
            Stats.Failures := 1;
            return Stats;
         end if;
         for I in 1 .. T.Count loop
            declare
               R : Fixture_Reader.Row renames T.Rows (I);
            begin
               if Fixture_Reader.Name_Of (R) = Name
                 and then Fixture_Reader.Method_Of (R) = Method
               then
                  Stats.Rows := Stats.Rows + 1;
                  if not Check (R, Evaluate (R), Stats) then
                     Stats.Failures := Stats.Failures + 1;
                     if Stats.First_Failure = 0 then
                        Stats.First_Failure := I;
                     end if;
                  end if;
               end if;
            end;
         end loop;
         if Stats.Rows = 0 then
            Stats.Failures := Stats.Failures + 1;
         end if;
         return Stats;
      end Run;
   end For_Real;
   package body Real_Tests is
      package Test_Euler is new Euler_Tests (Real);
      package Test_Secant is new Secant_Tests (Real);
      package Test_Alignment is new Alignment_Tests (Real);
      package Test_Beamcolumn is new Beamcolumn_Tests (Real);
      package Test_Johnson is new Johnson_Tests (Real);
      package Test_Plate is new Plate_Tests (Real);
      use Ricemath_Stability;

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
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

      procedure Test_Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
      begin
         Assert (Real'Digits >= 6, "the float type has too few digits");
         Assert
           (Display (Invalid ("e", "must be finite"))
            = "invalid input e: must be finite",
            "invalid input text");
         Assert
           (Display (Invalid ("", "")) = "invalid input : ", "empty text");
         Assert
           (Display (Not_Finite_Error)
            = "the result is not finite in the type",
            "not finite text");
         Assert
           (Display (Not_Converged_Error (0)) = "no convergence after 0 steps",
            "zero steps text");
         Assert
           (Display (Not_Converged_Error (4_294_967_295))
            = "no convergence after 4294967295 steps",
            "max steps text");
      end Test_Error_Text;

      procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
         F64 : constant Fixture_Reader.Table :=
           Fixture_Reader.Read_File ("tests/fixtures/cases.tsv");
         F32 : constant Fixture_Reader.Table :=
           Fixture_Reader.Read_File ("tests/fixtures/cases_f32.tsv");
      begin
         Assert (F64.Ok and then F64.Count = 656, "cases.tsv rows");
         Assert (F32.Ok and then F32.Count = 655, "cases_f32.tsv rows");
         Assert (Replay.Count (F64, "euler_load", "-") > 0, "euler rows");
         Assert (Eps > 0.0, "epsilon");
      end Test_Fixture_Rows;

      procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Head : constant String :=
           "function"
           & ASCII.HT
           & "method"
           & ASCII.HT
           & "case"
           & ASCII.HT
           & "args"
           & ASCII.HT
           & "index"
           & ASCII.HT
           & "error"
           & ASCII.HT
           & "o"
           & ASCII.HT
           & "scale"
           & ASCII.HT
           & "k"
           & ASCII.HT
           & "x";
         Good : constant String :=
           "f"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "c"
           & ASCII.HT
           & "1,nan"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "-inf"
           & ASCII.HT
           & "1"
           & ASCII.HT
           & "16"
           & ASCII.HT
           & "-";
         Bad  : constant String := "f" & ASCII.HT & "-";
         Ok   : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse
             ("# c" & ASCII.LF & Head & ASCII.LF & Good & ASCII.LF);
         Err  : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse
             ("# c"
              & ASCII.LF
              & Head
              & ASCII.LF
              & Good
              & ASCII.LF
              & Bad
              & ASCII.LF);
      begin
         Assert (Ok.Ok and then Ok.Count = 1, "one good row");
         Assert (Ok.Rows (1).Arg_Count = 2, "two args");
         Assert (Ok.Rows (1).Args (2) /= Ok.Rows (1).Args (2), "nan arg");
         Assert
           (Ok.Rows (1).O < 0.0 and then Ok.Rows (1).O + 1.0 = Ok.Rows (1).O,
            "-inf");
         Assert (not Err.Ok and then Err.Line = 4, "bad row names line 4");
      end Test_Bad_Row;

      --  Given line endings and a final row, parsing preserves every row.
      procedure Test_Reader_Edges (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         Head  : constant String :=
           "function"
           & ASCII.HT
           & "method"
           & ASCII.HT
           & "case"
           & ASCII.HT
           & "args"
           & ASCII.HT
           & "index"
           & ASCII.HT
           & "error"
           & ASCII.HT
           & "o"
           & ASCII.HT
           & "scale"
           & ASCII.HT
           & "k"
           & ASCII.HT
           & "x";
         Item  : constant String :=
           "f"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & ""
           & ASCII.HT
           & ""
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "1"
           & ASCII.HT
           & "16"
           & ASCII.HT
           & "-";
         Last  : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse (Head & ASCII.LF & Item & ASCII.LF & Item);
         CRLF  : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse
             (Head & ASCII.CR & ASCII.LF & Item & ASCII.CR & ASCII.LF);
         Empty : constant Fixture_Reader.Table := Fixture_Reader.Parse ("");
      begin
         Assert (Last.Ok and then Last.Count = 2, "unterminated last row");
         Assert (CRLF.Ok and then CRLF.Count = 1, "CRLF rows");
         Assert (CRLF.Rows (1).Arg_Count = 0, "empty arguments");
         Assert (CRLF.Rows (1).Label_Len = 0, "empty label");
         Assert (not Empty.Ok and then Empty.Line = 1, "missing header");
      end Test_Reader_Edges;

      --  Given either real type, helpers follow the Rust Float contract.
      procedure Test_Float_Helpers
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         package H is new Ricemath_Stability.Float_Helpers (Real);
         Expected_Pi : constant Real :=
           Real (Long_Float'Machine (3.141592653589793));
      begin
         Assert (H.Is_Nan (H.Nan), "quiet NaN");
         Assert (not H.Is_Finite (H.Infinity), "infinity");
         Assert (not H.Is_Finite (H.Nan), "NaN is not finite");
         Assert (H.Is_Finite (Real'Last), "largest finite");
         Assert (H.Min (H.Nan, 2.0) = 2.0, "min NaN first");
         Assert (H.Is_Nan (H.Min (2.0, H.Nan)), "min NaN second");
         Assert (H.Max (H.Nan, 2.0) = 2.0, "max NaN first");
         Assert (H.Is_Nan (H.Max (2.0, H.Nan)), "max NaN second");
         Assert (H.Abs_Value (-2.0) = 2.0, "absolute value");
         Assert (H.From_F64 (H.To_F64 (1.5)) = 1.5, "conversion");
         Assert (H.Is_Nan (H.From_F64 (H.To_F64 (H.Nan))), "NaN conversion");
         Assert
           (not H.Is_Finite (H.From_F64 (H.To_F64 (H.Infinity))),
            "infinity conversion");
         if Real'Machine_Mantissa = 24 then
            Assert
              (not H.Is_Finite (H.From_F64 (Long_Float'Last)),
               "narrowing overflow gives infinity");
         end if;
         Assert (H.From_U32 (4_294_967_295) > 4.0E9, "unsigned conversion");
         Assert (H.Pi = Expected_Pi, "pi rounds");
      end Test_Float_Helpers;

      procedure Test_Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class)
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
         R.X := 3.0;
         Assert (Replay.Passes (R, 1.0, 1.0E-3), "route X holds");
      end Test_Replay_Rules;

      --  Given selected rows, replay checks errors, indices and both routes.
      procedure Test_Replay_Execution
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         package Runner is new Replay.For_Real (Real);
         Table : Fixture_Reader.Table;
         Stats : Runner.Report;
         Wrong : Boolean := False;
         function Evaluate (R : Fixture_Reader.Row) return Runner.Result is
         begin
            if R.Error_Len > 1 then
               if Wrong then
                  return
                    (Success => False, Length => 0, Fault => Not_Finite_Error);
               end if;
               return
                 (Success => False,
                  Length  => 0,
                  Fault   => Invalid ("e", "must be finite"));
            end if;
            return
              (Success => True,
               Length  => (if Wrong then 0 else 2),
               Items   => [1 => 99.0, others => 1.0]);
         end Evaluate;
      begin
         Table.Ok := True;
         Table.Count := 2;
         Table.Rows := new Fixture_Reader.Row_Array (1 .. 2);
         for R of Table.Rows.all loop
            R.Function_Name (1) := 'f';
            R.Function_Len := 1;
            R.Method (1) := '-';
            R.Method_Len := 1;
            R.Error (1) := '-';
            R.Error_Len := 1;
            R.Index := 1;
            R.O := 1.0;
            R.Scale := 1.0;
            R.K := 16.0;
            R.Has_X := True;
            R.X := 1.0;
         end loop;
         Table.Rows (2).Error (1 .. 14) := "InvalidInput:e";
         Table.Rows (2).Error_Len := 14;
         Stats := Runner.Run (Table, "f", "-", Evaluate'Access);
         Assert
           (Stats.Rows = 2
            and then Stats.Error_Rows = 1
            and then Stats.X_Rows = 1
            and then Stats.Failures = 0,
            "successful replay");
         Wrong := True;
         Stats := Runner.Run (Table, "f", "-", Evaluate'Access);
         Assert
           (Stats.Failures = 2 and then Stats.First_Failure = 1,
            "missing result and wrong error fail");
         Stats := Runner.Run (Table, "absent", "-", Evaluate'Access);
         Assert (Stats.Failures = 1, "missing rows fail");
      end Test_Replay_Execution;

      overriding
      procedure Register_Tests (T : in out Test) is
      begin
         Register_Routine
           (T,
            Test_Euler.Run'Unrestricted_Access,
            "Euler fixtures and properties");
         Register_Routine
           (T,
            Test_Secant.Run'Unrestricted_Access,
            "Secant fixtures and properties");
         Register_Routine
           (T, Test_Alignment.Run'Unrestricted_Access, "alignment");
         Register_Routine
           (T, Test_Beamcolumn.Run'Unrestricted_Access, "beamcolumn");
         Register_Routine
           (T, Test_Johnson.Run'Unrestricted_Access, "johnson and ltb");
         Register_Routine
           (T, Test_Plate.Run'Unrestricted_Access, "plate and torsional");
         Register_Routine
           (T, Test_Replay_Execution'Unrestricted_Access, "Replay execution");
         Register_Routine
           (T, Test_Reader_Edges'Unrestricted_Access, "Reader edge cases");
         Register_Routine
           (T, Test_Float_Helpers'Unrestricted_Access, "Float helpers");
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

      overriding
      function Name (T : Test) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Real tests");
      end Name;

   end Real_Tests;
end Replay;
