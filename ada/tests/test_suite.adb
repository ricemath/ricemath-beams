with AUnit.Test_Cases;
with Ricemath_Beams_Tests;

package body Test_Suite is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Cases  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Beams_Tests.Test_Case;
   begin
      Result.Add_Test (Cases);
      return Result;
   end Suite;
end Test_Suite;
