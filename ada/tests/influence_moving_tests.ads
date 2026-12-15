with AUnit.Test_Cases;

package Influence_Moving_Tests is
   pragma SPARK_Mode (Off); --  AUnit tests use float arithmetic and I/O.
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Influence_Moving_Tests;
