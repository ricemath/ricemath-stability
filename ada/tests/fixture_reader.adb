with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Fixture_Reader
  with SPARK_Mode => Off  --  The test reader parses IEEE special values.
is

   Columns : constant String :=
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

   function Mul (A, B : Long_Float) return Long_Float
   is (A * B);

   function Reason_Of (T : Table) return String is
   begin
      for I in reverse T.Reason'Range loop
         if T.Reason (I) /= ' ' then
            return T.Reason (1 .. I);
         end if;
      end loop;
      return "";
   end Reason_Of;

   function Number (Field : String; Ok : out Boolean) return Long_Float is
      Inf : constant Long_Float := Mul (Long_Float'Last, 2.0);
   begin
      Ok := True;
      if Field = "-" or else Field = "nan" then
         return Inf - Inf;
      elsif Field = "inf" then
         return Inf;
      elsif Field = "-inf" then
         return -Inf;
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         Ok := False;
         return 0.0;
   end Number;

   procedure Fail (T : in out Table; Line : Positive; Why : String) is
   begin
      T.Ok := False;
      T.Line := Line;
      T.Reason := [others => ' '];
      T.Reason (1 .. Natural'Min (Why'Length, 64)) :=
        Why (Why'First .. Why'First + Natural'Min (Why'Length, 64) - 1);
   end Fail;

   procedure Put
     (Dest : out String; Len : out Natural; Src : String; Ok : out Boolean) is
   begin
      Ok := Src'Length <= Dest'Length;
      Len := 0;
      if Ok then
         Len := Src'Length;
         Dest (Dest'First .. Dest'First + Len - 1) := Src;
      end if;
   end Put;

   --  Split a line at tabs; Fields (I) = (First, Last).
   type Span is record
      First, Last : Natural;
   end record;
   type Span_Array is array (1 .. 10) of Span;

   procedure Split (L : String; S : out Span_Array; N : out Natural) is
      Start : Natural := L'First;
   begin
      N := 0;
      S := [others => (1, 0)];
      for I in L'First .. L'Last + 1 loop
         if I > L'Last or else L (I) = ASCII.HT then
            N := N + 1;
            if N <= S'Last then
               S (N) := (Start, I - 1);
            end if;
            Start := I + 1;
         end if;
      end loop;
   end Split;

   procedure Parse_Args (L : String; R : in out Row; Ok : out Boolean) is
      Start : Natural := L'First;
      V_Ok  : Boolean;
   begin
      Ok := True;
      R.Arg_Count := 0;
      if L'Length = 0 then
         return;
      end if;
      for I in L'First .. L'Last + 1 loop
         if I > L'Last or else L (I) = ',' then
            if R.Arg_Count = Max_Args then
               Ok := False;
               return;
            end if;
            R.Arg_Count := R.Arg_Count + 1;
            R.Args (R.Arg_Count) := Number (L (Start .. I - 1), V_Ok);
            Ok := Ok and V_Ok;
            Start := I + 1;
         end if;
      end loop;
   end Parse_Args;

   procedure Parse_Row
     (L : String; R : out Row; Ok : out Boolean; Why : out Unbounded_String)
   is
      S             : Span_Array;
      N             : Natural;
      A, B, C, D, E : Boolean;
      Num           : Boolean;
   begin
      R := (others => <>);
      Why := Null_Unbounded_String;
      Split (L, S, N);
      if N /= 10 then
         Ok := False;
         Why := To_Unbounded_String ("bad field count");
         return;
      end if;
      Put (R.Function_Name, R.Function_Len, L (S (1).First .. S (1).Last), A);
      Put (R.Method, R.Method_Len, L (S (2).First .. S (2).Last), B);
      Put (R.Label, R.Label_Len, L (S (3).First .. S (3).Last), C);
      Put (R.Error, R.Error_Len, L (S (6).First .. S (6).Last), D);
      Parse_Args (L (S (4).First .. S (4).Last), R, E);
      Ok := A and B and C and D and E;
      begin
         R.Index := Natural'Value (L (S (5).First .. S (5).Last));
      exception
         when Constraint_Error =>
            Ok := False;
      end;
      R.O := Number (L (S (7).First .. S (7).Last), Num);
      Ok := Ok and Num;
      R.Scale := Number (L (S (8).First .. S (8).Last), Num);
      Ok := Ok and Num;
      R.K := Number (L (S (9).First .. S (9).Last), Num);
      Ok := Ok and Num;
      R.Has_X := L (S (10).First .. S (10).Last) /= "-";
      if R.Has_X then
         R.X := Number (L (S (10).First .. S (10).Last), Num);
         Ok := Ok and Num;
      end if;
      if not Ok then
         Why := To_Unbounded_String ("bad field");
      end if;
   end Parse_Row;

   function Parse (Text : String) return Table is
      T        : Table;
      Line_No  : Natural := 0;
      Start    : Natural := Text'First;
      Seen_Col : Boolean := False;
      Rows     : Row_Array_Access;
      Total    : Natural := 0;
   begin
      for C of Text loop
         if C = ASCII.LF then
            Total := Total + 1;
         end if;
      end loop;
      Rows := new Row_Array (1 .. Natural'Max (Total, 1));
      T.Rows := Rows;
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ASCII.LF then
            if I > Start or else I <= Text'Last then
               Line_No := Line_No + 1;
               declare
                  Last : constant Natural :=
                    (if I > Start and then Text (I - 1) = ASCII.CR
                     then I - 2
                     else I - 1);
                  L    : constant String := Text (Start .. Last);
                  R    : Row;
                  Ok   : Boolean;
                  Why  : Unbounded_String;
               begin
                  if L'Length = 0 and then I > Text'Last then
                     null;
                  elsif L'Length > 0 and then L (L'First) = '#' then
                     null;
                  elsif not Seen_Col then
                     if L /= Columns then
                        Fail (T, Line_No, "bad column line");
                        return T;
                     end if;
                     Seen_Col := True;
                  else
                     Parse_Row (L, R, Ok, Why);
                     if not Ok then
                        Fail (T, Line_No, To_String (Why));
                        return T;
                     end if;
                     T.Count := T.Count + 1;
                     Rows (T.Count) := R;
                  end if;
               end;
            end if;
            Start := I + 1;
         end if;
      end loop;
      T.Ok := Seen_Col;
      if not Seen_Col then
         Fail (T, Line_No + 1, "no column line");
      end if;
      return T;
   end Parse;

   function Read_File (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         declare
            T : Table;
         begin
            Fail (T, 1, "cannot open file");
            return T;
         end;
   end Read_File;

end Fixture_Reader;
