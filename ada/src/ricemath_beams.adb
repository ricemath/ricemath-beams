package body Ricemath_Beams is
   function Invalid (Name, Reason : Text) return Error
   is (Kind => Invalid_Input, Name => Name, Reason => Reason);

   function Mismatch (Name : Text; Expected, Found : Natural) return Error
   is (Kind       => Length_Mismatch,
       Slice_Name => Name,
       Expected   => Expected,
       Found      => Found);

   function No_Value_Error (Reason : Text) return Error
   is (Kind => No_Value, No_Value_Reason => Reason);

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input   =>
            return "invalid input " & E.Name.all & ": " & E.Reason.all;

         when Length_Mismatch =>
            return
              "slice "
              & E.Slice_Name.all
              & " has length "
              & Image (E.Found)
              & ", needed is "
              & Image (E.Expected);

         when No_Value        =>
            return "no value: " & E.No_Value_Reason.all;
      end case;
   end Error_Text;
end Ricemath_Beams;
