package body Replay is

   function Passes
     (R : Fixture_Reader.Row; Y, Eps : Long_Float) return Boolean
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

end Replay;
