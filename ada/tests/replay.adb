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
         Eps : constant Long_Float := Long_Float (Real'Epsilon);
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
end Replay;
