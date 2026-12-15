with Fixture_Reader;

--  Test code: the comparison rules of the Rust replay helper.
package Replay is

   --  Route O: |y - o| <= k * eps * scale. Route X, where the row has x:
   --  |y - x| <= k * eps * scale + |x - o|. A NaN result fails.
   function Passes
     (R : Fixture_Reader.Row; Y, Eps : Long_Float) return Boolean;

   --  The rows of the function and method in the table.
   function Count
     (T : Fixture_Reader.Table; Name, Method : String) return Natural;

end Replay;
