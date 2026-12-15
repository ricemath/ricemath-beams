pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E067 : Short_Integer; pragma Import (Ada, E067, "system__os_lib_E");
   E014 : Short_Integer; pragma Import (Ada, E014, "ada__exceptions_E");
   E010 : Short_Integer; pragma Import (Ada, E010, "system__soft_links_E");
   E008 : Short_Integer; pragma Import (Ada, E008, "system__exception_table_E");
   E005 : Short_Integer; pragma Import (Ada, E005, "ada__containers_E");
   E062 : Short_Integer; pragma Import (Ada, E062, "ada__io_exceptions_E");
   E023 : Short_Integer; pragma Import (Ada, E023, "ada__numerics_E");
   E049 : Short_Integer; pragma Import (Ada, E049, "ada__strings_E");
   E051 : Short_Integer; pragma Import (Ada, E051, "ada__strings__maps_E");
   E054 : Short_Integer; pragma Import (Ada, E054, "ada__strings__maps__constants_E");
   E037 : Short_Integer; pragma Import (Ada, E037, "interfaces__c_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__exceptions_E");
   E078 : Short_Integer; pragma Import (Ada, E078, "system__object_reader_E");
   E044 : Short_Integer; pragma Import (Ada, E044, "system__dwarf_lines_E");
   E097 : Short_Integer; pragma Import (Ada, E097, "system__soft_links__initialize_E");
   E032 : Short_Integer; pragma Import (Ada, E032, "system__traceback__symbolic_E");
   E229 : Short_Integer; pragma Import (Ada, E229, "ada__assertions_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__utf_encoding_E");
   E111 : Short_Integer; pragma Import (Ada, E111, "ada__tags_E");
   E101 : Short_Integer; pragma Import (Ada, E101, "ada__strings__text_buffers_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "gnat_E");
   E148 : Short_Integer; pragma Import (Ada, E148, "ada__streams_E");
   E160 : Short_Integer; pragma Import (Ada, E160, "system__file_control_block_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "system__finalization_root_E");
   E157 : Short_Integer; pragma Import (Ada, E157, "ada__finalization_E");
   E156 : Short_Integer; pragma Import (Ada, E156, "system__file_io_E");
   E179 : Short_Integer; pragma Import (Ada, E179, "system__storage_pools_E");
   E177 : Short_Integer; pragma Import (Ada, E177, "system__finalization_masters_E");
   E231 : Short_Integer; pragma Import (Ada, E231, "system__storage_pools__subpools_E");
   E242 : Short_Integer; pragma Import (Ada, E242, "ada__strings__unbounded_E");
   E136 : Short_Integer; pragma Import (Ada, E136, "ada__calendar_E");
   E146 : Short_Integer; pragma Import (Ada, E146, "ada__text_io_E");
   E181 : Short_Integer; pragma Import (Ada, E181, "system__pool_global_E");
   E117 : Short_Integer; pragma Import (Ada, E117, "aunit_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit__memory_E");
   E126 : Short_Integer; pragma Import (Ada, E126, "aunit__memory__utils_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "ada_containers__aunit_lists_E");
   E175 : Short_Integer; pragma Import (Ada, E175, "aunit__tests_E");
   E130 : Short_Integer; pragma Import (Ada, E130, "aunit__time_measure_E");
   E128 : Short_Integer; pragma Import (Ada, E128, "aunit__test_results_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__assertions_E");
   E190 : Short_Integer; pragma Import (Ada, E190, "aunit__test_filters_E");
   E192 : Short_Integer; pragma Import (Ada, E192, "aunit__simple_test_cases_E");
   E187 : Short_Integer; pragma Import (Ada, E187, "aunit__reporter_E");
   E204 : Short_Integer; pragma Import (Ada, E204, "aunit__reporter__text_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__test_cases_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__test_suites_E");
   E210 : Short_Integer; pragma Import (Ada, E210, "aunit__run_E");
   E223 : Short_Integer; pragma Import (Ada, E223, "ricemath_beams_E");
   E225 : Short_Integer; pragma Import (Ada, E225, "ricemath_beams__floats_E");
   E217 : Short_Integer; pragma Import (Ada, E217, "fixture_replay_E");
   E257 : Short_Integer; pragma Import (Ada, E257, "ricemath_beams__influence_E");
   E259 : Short_Integer; pragma Import (Ada, E259, "ricemath_beams__moving_E");
   E254 : Short_Integer; pragma Import (Ada, E254, "ricemath_beams__search_E");
   E252 : Short_Integer; pragma Import (Ada, E252, "ricemath_beams__continuous_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      declare
         procedure F1;
         pragma Import (Ada, F1, "fixture_replay__finalize_body");
      begin
         E217 := E217 - 1;
         F1;
      end;
      declare
         procedure F2;
         pragma Import (Ada, F2, "fixture_replay__finalize_spec");
      begin
         F2;
      end;
      E212 := E212 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "aunit__test_suites__finalize_spec");
      begin
         F3;
      end;
      E214 := E214 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "aunit__test_cases__finalize_spec");
      begin
         F4;
      end;
      E204 := E204 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "aunit__reporter__text__finalize_spec");
      begin
         F5;
      end;
      E190 := E190 - 1;
      E192 := E192 - 1;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__simple_test_cases__finalize_spec");
      begin
         F6;
      end;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__test_filters__finalize_spec");
      begin
         F7;
      end;
      E121 := E121 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__assertions__finalize_spec");
      begin
         F8;
      end;
      E128 := E128 - 1;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__test_results__finalize_spec");
      begin
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "aunit__tests__finalize_spec");
      begin
         E175 := E175 - 1;
         F10;
      end;
      E181 := E181 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "system__pool_global__finalize_spec");
      begin
         F11;
      end;
      E146 := E146 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "ada__text_io__finalize_spec");
      begin
         F12;
      end;
      E242 := E242 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "ada__strings__unbounded__finalize_spec");
      begin
         F13;
      end;
      E231 := E231 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "system__storage_pools__subpools__finalize_spec");
      begin
         F14;
      end;
      E177 := E177 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "system__finalization_masters__finalize_spec");
      begin
         F15;
      end;
      declare
         procedure F16;
         pragma Import (Ada, F16, "system__file_io__finalize_body");
      begin
         E156 := E156 - 1;
         F16;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E008 := E008 + 1;
      Ada.Containers'Elab_Spec;
      E005 := E005 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E062 := E062 + 1;
      Ada.Numerics'Elab_Spec;
      E023 := E023 + 1;
      Ada.Strings'Elab_Spec;
      E049 := E049 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E051 := E051 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E054 := E054 + 1;
      Interfaces.C'Elab_Spec;
      E037 := E037 + 1;
      System.Exceptions'Elab_Spec;
      E017 := E017 + 1;
      System.Object_Reader'Elab_Spec;
      E078 := E078 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E044 := E044 + 1;
      System.Os_Lib'Elab_Body;
      E067 := E067 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E097 := E097 + 1;
      E010 := E010 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E032 := E032 + 1;
      E014 := E014 + 1;
      Ada.Assertions'Elab_Spec;
      E229 := E229 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E103 := E103 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E111 := E111 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E101 := E101 + 1;
      Gnat'Elab_Spec;
      E184 := E184 + 1;
      Ada.Streams'Elab_Spec;
      E148 := E148 + 1;
      System.File_Control_Block'Elab_Spec;
      E160 := E160 + 1;
      System.Finalization_Root'Elab_Spec;
      E159 := E159 + 1;
      Ada.Finalization'Elab_Spec;
      E157 := E157 + 1;
      System.File_Io'Elab_Body;
      E156 := E156 + 1;
      System.Storage_Pools'Elab_Spec;
      E179 := E179 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E177 := E177 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E231 := E231 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E242 := E242 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E136 := E136 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E146 := E146 + 1;
      System.Pool_Global'Elab_Spec;
      E181 := E181 + 1;
      E119 := E119 + 1;
      E117 := E117 + 1;
      E126 := E126 + 1;
      E123 := E123 + 1;
      Aunit.Tests'Elab_Spec;
      E175 := E175 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E130 := E130 + 1;
      Aunit.Test_Results'Elab_Spec;
      E128 := E128 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E121 := E121 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E192 := E192 + 1;
      E190 := E190 + 1;
      Aunit.Reporter'Elab_Spec;
      E187 := E187 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E204 := E204 + 1;
      Aunit.Test_Cases'Elab_Spec;
      E214 := E214 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E212 := E212 + 1;
      E210 := E210 + 1;
      E223 := E223 + 1;
      E225 := E225 + 1;
      Fixture_Replay'Elab_Spec;
      Fixture_Replay'Elab_Body;
      E217 := E217 + 1;
      E257 := E257 + 1;
      E259 := E259 + 1;
      E254 := E254 + 1;
      E252 := E252 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/ricemath_beams.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/ricemath_beams-floats.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/fixture_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/ricemath_beams-influence.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/ricemath_beams-moving.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/influence_moving_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/ricemath_beams-search.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/ricemath_beams-continuous.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/continuous_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/search_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/test_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/tests/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128827-ec1e0b84fe454f7a9b02b49939a4980c/demand-27ac776b2d7a455881908b406fb2501b-20261214-221715/work/ada/obj/lib/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -ldl
--  END Object file/option list   

end ada_main;
