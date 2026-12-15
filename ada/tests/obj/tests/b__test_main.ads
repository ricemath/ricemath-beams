pragma Warnings (Off);
pragma Ada_95;
with System;
with System.Parameters;
with System.Secondary_Stack;
package ada_main is

   gnat_argc : Integer;
   gnat_argv : System.Address;
   gnat_envp : System.Address;

   pragma Import (C, gnat_argc);
   pragma Import (C, gnat_argv);
   pragma Import (C, gnat_envp);

   gnat_exit_status : Integer;
   pragma Import (C, gnat_exit_status);

   GNAT_Version : constant String :=
                    "GNAT Version: 14.3.0" & ASCII.NUL;
   pragma Export (C, GNAT_Version, "__gnat_version");

   GNAT_Version_Address : constant System.Address := GNAT_Version'Address;
   pragma Export (C, GNAT_Version_Address, "__gnat_version_address");

   Ada_Main_Program_Name : constant String := "_ada_test_main" & ASCII.NUL;
   pragma Export (C, Ada_Main_Program_Name, "__gnat_ada_main_program_name");

   procedure adainit;
   pragma Export (C, adainit, "adainit");

   procedure adafinal;
   pragma Export (C, adafinal, "adafinal");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer;
   pragma Export (C, main, "main");

   type Version_32 is mod 2 ** 32;
   u00001 : constant Version_32 := 16#21b43857#;
   pragma Export (C, u00001, "test_mainB");
   u00002 : constant Version_32 := 16#30305195#;
   pragma Export (C, u00002, "system__standard_libraryB");
   u00003 : constant Version_32 := 16#0626cc96#;
   pragma Export (C, u00003, "system__standard_libraryS");
   u00004 : constant Version_32 := 16#76789da1#;
   pragma Export (C, u00004, "adaS");
   u00005 : constant Version_32 := 16#179d7d28#;
   pragma Export (C, u00005, "ada__containersS");
   u00006 : constant Version_32 := 16#14286b0f#;
   pragma Export (C, u00006, "systemS");
   u00007 : constant Version_32 := 16#c71e6c8a#;
   pragma Export (C, u00007, "system__exception_tableB");
   u00008 : constant Version_32 := 16#99031d16#;
   pragma Export (C, u00008, "system__exception_tableS");
   u00009 : constant Version_32 := 16#fd5f5f4c#;
   pragma Export (C, u00009, "system__soft_linksB");
   u00010 : constant Version_32 := 16#d16573bf#;
   pragma Export (C, u00010, "system__soft_linksS");
   u00011 : constant Version_32 := 16#c6762a49#;
   pragma Export (C, u00011, "system__secondary_stackB");
   u00012 : constant Version_32 := 16#2eda6d4e#;
   pragma Export (C, u00012, "system__secondary_stackS");
   u00013 : constant Version_32 := 16#9a5d1b93#;
   pragma Export (C, u00013, "ada__exceptionsB");
   u00014 : constant Version_32 := 16#f0e06e51#;
   pragma Export (C, u00014, "ada__exceptionsS");
   u00015 : constant Version_32 := 16#0740df23#;
   pragma Export (C, u00015, "ada__exceptions__last_chance_handlerB");
   u00016 : constant Version_32 := 16#a028f72d#;
   pragma Export (C, u00016, "ada__exceptions__last_chance_handlerS");
   u00017 : constant Version_32 := 16#268dd43d#;
   pragma Export (C, u00017, "system__exceptionsS");
   u00018 : constant Version_32 := 16#69416224#;
   pragma Export (C, u00018, "system__exceptions__machineB");
   u00019 : constant Version_32 := 16#46355a4a#;
   pragma Export (C, u00019, "system__exceptions__machineS");
   u00020 : constant Version_32 := 16#7706238d#;
   pragma Export (C, u00020, "system__exceptions_debugB");
   u00021 : constant Version_32 := 16#2426335c#;
   pragma Export (C, u00021, "system__exceptions_debugS");
   u00022 : constant Version_32 := 16#36b7284e#;
   pragma Export (C, u00022, "system__img_intS");
   u00023 : constant Version_32 := 16#f2c63a02#;
   pragma Export (C, u00023, "ada__numericsS");
   u00024 : constant Version_32 := 16#174f5472#;
   pragma Export (C, u00024, "ada__numerics__big_numbersS");
   u00025 : constant Version_32 := 16#ee021456#;
   pragma Export (C, u00025, "system__unsigned_typesS");
   u00026 : constant Version_32 := 16#d8f6bfe7#;
   pragma Export (C, u00026, "system__storage_elementsS");
   u00027 : constant Version_32 := 16#5c7d9c20#;
   pragma Export (C, u00027, "system__tracebackB");
   u00028 : constant Version_32 := 16#92b29fb2#;
   pragma Export (C, u00028, "system__tracebackS");
   u00029 : constant Version_32 := 16#5f6b6486#;
   pragma Export (C, u00029, "system__traceback_entriesB");
   u00030 : constant Version_32 := 16#dc34d483#;
   pragma Export (C, u00030, "system__traceback_entriesS");
   u00031 : constant Version_32 := 16#b27c8a69#;
   pragma Export (C, u00031, "system__traceback__symbolicB");
   u00032 : constant Version_32 := 16#140ceb78#;
   pragma Export (C, u00032, "system__traceback__symbolicS");
   u00033 : constant Version_32 := 16#701f9d88#;
   pragma Export (C, u00033, "ada__exceptions__tracebackB");
   u00034 : constant Version_32 := 16#26ed0985#;
   pragma Export (C, u00034, "ada__exceptions__tracebackS");
   u00035 : constant Version_32 := 16#9111f9c1#;
   pragma Export (C, u00035, "interfacesS");
   u00036 : constant Version_32 := 16#0390ef72#;
   pragma Export (C, u00036, "interfaces__cB");
   u00037 : constant Version_32 := 16#8e542f5c#;
   pragma Export (C, u00037, "interfaces__cS");
   u00038 : constant Version_32 := 16#3007a9ef#;
   pragma Export (C, u00038, "system__parametersB");
   u00039 : constant Version_32 := 16#b586c053#;
   pragma Export (C, u00039, "system__parametersS");
   u00040 : constant Version_32 := 16#0978786d#;
   pragma Export (C, u00040, "system__bounded_stringsB");
   u00041 : constant Version_32 := 16#63d54a16#;
   pragma Export (C, u00041, "system__bounded_stringsS");
   u00042 : constant Version_32 := 16#0b355bcd#;
   pragma Export (C, u00042, "system__crtlS");
   u00043 : constant Version_32 := 16#a604bd9c#;
   pragma Export (C, u00043, "system__dwarf_linesB");
   u00044 : constant Version_32 := 16#f38e5e19#;
   pragma Export (C, u00044, "system__dwarf_linesS");
   u00045 : constant Version_32 := 16#5b4659fa#;
   pragma Export (C, u00045, "ada__charactersS");
   u00046 : constant Version_32 := 16#9de61c25#;
   pragma Export (C, u00046, "ada__characters__handlingB");
   u00047 : constant Version_32 := 16#729cc5db#;
   pragma Export (C, u00047, "ada__characters__handlingS");
   u00048 : constant Version_32 := 16#cde9ea2d#;
   pragma Export (C, u00048, "ada__characters__latin_1S");
   u00049 : constant Version_32 := 16#e6d4fa36#;
   pragma Export (C, u00049, "ada__stringsS");
   u00050 : constant Version_32 := 16#c5e1e773#;
   pragma Export (C, u00050, "ada__strings__mapsB");
   u00051 : constant Version_32 := 16#6feaa257#;
   pragma Export (C, u00051, "ada__strings__mapsS");
   u00052 : constant Version_32 := 16#b451a498#;
   pragma Export (C, u00052, "system__bit_opsB");
   u00053 : constant Version_32 := 16#d9dbc733#;
   pragma Export (C, u00053, "system__bit_opsS");
   u00054 : constant Version_32 := 16#b459efcb#;
   pragma Export (C, u00054, "ada__strings__maps__constantsS");
   u00055 : constant Version_32 := 16#a0d3d22b#;
   pragma Export (C, u00055, "system__address_imageB");
   u00056 : constant Version_32 := 16#b5c4f635#;
   pragma Export (C, u00056, "system__address_imageS");
   u00057 : constant Version_32 := 16#7da15eb1#;
   pragma Export (C, u00057, "system__img_unsS");
   u00058 : constant Version_32 := 16#20ec7aa3#;
   pragma Export (C, u00058, "system__ioB");
   u00059 : constant Version_32 := 16#8a6a9c40#;
   pragma Export (C, u00059, "system__ioS");
   u00060 : constant Version_32 := 16#e15ca368#;
   pragma Export (C, u00060, "system__mmapB");
   u00061 : constant Version_32 := 16#da9a152c#;
   pragma Export (C, u00061, "system__mmapS");
   u00062 : constant Version_32 := 16#367911c4#;
   pragma Export (C, u00062, "ada__io_exceptionsS");
   u00063 : constant Version_32 := 16#dd82c35a#;
   pragma Export (C, u00063, "system__mmap__os_interfaceB");
   u00064 : constant Version_32 := 16#37fd3b64#;
   pragma Export (C, u00064, "system__mmap__os_interfaceS");
   u00065 : constant Version_32 := 16#c8a05a18#;
   pragma Export (C, u00065, "system__mmap__unixS");
   u00066 : constant Version_32 := 16#29c68ba2#;
   pragma Export (C, u00066, "system__os_libB");
   u00067 : constant Version_32 := 16#ee44bb50#;
   pragma Export (C, u00067, "system__os_libS");
   u00068 : constant Version_32 := 16#94d23d25#;
   pragma Export (C, u00068, "system__atomic_operations__test_and_setB");
   u00069 : constant Version_32 := 16#57acee8e#;
   pragma Export (C, u00069, "system__atomic_operations__test_and_setS");
   u00070 : constant Version_32 := 16#d34b112a#;
   pragma Export (C, u00070, "system__atomic_operationsS");
   u00071 : constant Version_32 := 16#553a519e#;
   pragma Export (C, u00071, "system__atomic_primitivesB");
   u00072 : constant Version_32 := 16#5f776048#;
   pragma Export (C, u00072, "system__atomic_primitivesS");
   u00073 : constant Version_32 := 16#b98923bf#;
   pragma Export (C, u00073, "system__case_utilB");
   u00074 : constant Version_32 := 16#db3bbc5a#;
   pragma Export (C, u00074, "system__case_utilS");
   u00075 : constant Version_32 := 16#256dbbe5#;
   pragma Export (C, u00075, "system__stringsB");
   u00076 : constant Version_32 := 16#8faa6b17#;
   pragma Export (C, u00076, "system__stringsS");
   u00077 : constant Version_32 := 16#edf7b7b1#;
   pragma Export (C, u00077, "system__object_readerB");
   u00078 : constant Version_32 := 16#87571f07#;
   pragma Export (C, u00078, "system__object_readerS");
   u00079 : constant Version_32 := 16#75406883#;
   pragma Export (C, u00079, "system__val_lliS");
   u00080 : constant Version_32 := 16#838eea00#;
   pragma Export (C, u00080, "system__val_lluS");
   u00081 : constant Version_32 := 16#47d9a892#;
   pragma Export (C, u00081, "system__sparkS");
   u00082 : constant Version_32 := 16#a571a4dc#;
   pragma Export (C, u00082, "system__spark__cut_operationsB");
   u00083 : constant Version_32 := 16#629c0fb7#;
   pragma Export (C, u00083, "system__spark__cut_operationsS");
   u00084 : constant Version_32 := 16#1bac5121#;
   pragma Export (C, u00084, "system__val_utilB");
   u00085 : constant Version_32 := 16#b851cf14#;
   pragma Export (C, u00085, "system__val_utilS");
   u00086 : constant Version_32 := 16#bad10b33#;
   pragma Export (C, u00086, "system__exception_tracesB");
   u00087 : constant Version_32 := 16#f8b00269#;
   pragma Export (C, u00087, "system__exception_tracesS");
   u00088 : constant Version_32 := 16#fd158a37#;
   pragma Export (C, u00088, "system__wch_conB");
   u00089 : constant Version_32 := 16#cd2b486c#;
   pragma Export (C, u00089, "system__wch_conS");
   u00090 : constant Version_32 := 16#5c289972#;
   pragma Export (C, u00090, "system__wch_stwB");
   u00091 : constant Version_32 := 16#e03a646d#;
   pragma Export (C, u00091, "system__wch_stwS");
   u00092 : constant Version_32 := 16#7cd63de5#;
   pragma Export (C, u00092, "system__wch_cnvB");
   u00093 : constant Version_32 := 16#cbeb821c#;
   pragma Export (C, u00093, "system__wch_cnvS");
   u00094 : constant Version_32 := 16#e538de43#;
   pragma Export (C, u00094, "system__wch_jisB");
   u00095 : constant Version_32 := 16#7e5ce036#;
   pragma Export (C, u00095, "system__wch_jisS");
   u00096 : constant Version_32 := 16#0286ce9f#;
   pragma Export (C, u00096, "system__soft_links__initializeB");
   u00097 : constant Version_32 := 16#2ed17187#;
   pragma Export (C, u00097, "system__soft_links__initializeS");
   u00098 : constant Version_32 := 16#8599b27b#;
   pragma Export (C, u00098, "system__stack_checkingB");
   u00099 : constant Version_32 := 16#d3777e19#;
   pragma Export (C, u00099, "system__stack_checkingS");
   u00100 : constant Version_32 := 16#a201b8c5#;
   pragma Export (C, u00100, "ada__strings__text_buffersB");
   u00101 : constant Version_32 := 16#a7cfd09b#;
   pragma Export (C, u00101, "ada__strings__text_buffersS");
   u00102 : constant Version_32 := 16#8b7604c4#;
   pragma Export (C, u00102, "ada__strings__utf_encodingB");
   u00103 : constant Version_32 := 16#c9e86997#;
   pragma Export (C, u00103, "ada__strings__utf_encodingS");
   u00104 : constant Version_32 := 16#bb780f45#;
   pragma Export (C, u00104, "ada__strings__utf_encoding__stringsB");
   u00105 : constant Version_32 := 16#b85ff4b6#;
   pragma Export (C, u00105, "ada__strings__utf_encoding__stringsS");
   u00106 : constant Version_32 := 16#d1d1ed0b#;
   pragma Export (C, u00106, "ada__strings__utf_encoding__wide_stringsB");
   u00107 : constant Version_32 := 16#5678478f#;
   pragma Export (C, u00107, "ada__strings__utf_encoding__wide_stringsS");
   u00108 : constant Version_32 := 16#c2b98963#;
   pragma Export (C, u00108, "ada__strings__utf_encoding__wide_wide_stringsB");
   u00109 : constant Version_32 := 16#d7af3358#;
   pragma Export (C, u00109, "ada__strings__utf_encoding__wide_wide_stringsS");
   u00110 : constant Version_32 := 16#0d5e09a4#;
   pragma Export (C, u00110, "ada__tagsB");
   u00111 : constant Version_32 := 16#2a9756e0#;
   pragma Export (C, u00111, "ada__tagsS");
   u00112 : constant Version_32 := 16#3548d972#;
   pragma Export (C, u00112, "system__htableB");
   u00113 : constant Version_32 := 16#95f133e4#;
   pragma Export (C, u00113, "system__htableS");
   u00114 : constant Version_32 := 16#1f1abe38#;
   pragma Export (C, u00114, "system__string_hashB");
   u00115 : constant Version_32 := 16#32b4b39b#;
   pragma Export (C, u00115, "system__string_hashS");
   u00116 : constant Version_32 := 16#442efae0#;
   pragma Export (C, u00116, "aunitB");
   u00117 : constant Version_32 := 16#76cdf7c6#;
   pragma Export (C, u00117, "aunitS");
   u00118 : constant Version_32 := 16#b6c145a2#;
   pragma Export (C, u00118, "aunit__memoryB");
   u00119 : constant Version_32 := 16#c2d4cd8f#;
   pragma Export (C, u00119, "aunit__memoryS");
   u00120 : constant Version_32 := 16#f1db610e#;
   pragma Export (C, u00120, "aunit__assertionsB");
   u00121 : constant Version_32 := 16#f6326ff1#;
   pragma Export (C, u00121, "aunit__assertionsS");
   u00122 : constant Version_32 := 16#df831941#;
   pragma Export (C, u00122, "ada_containers__aunit_listsB");
   u00123 : constant Version_32 := 16#c8d9569a#;
   pragma Export (C, u00123, "ada_containers__aunit_listsS");
   u00124 : constant Version_32 := 16#11329e00#;
   pragma Export (C, u00124, "ada_containersS");
   u00125 : constant Version_32 := 16#9b1c7ff2#;
   pragma Export (C, u00125, "aunit__memory__utilsB");
   u00126 : constant Version_32 := 16#fb2f6c57#;
   pragma Export (C, u00126, "aunit__memory__utilsS");
   u00127 : constant Version_32 := 16#b891ec3b#;
   pragma Export (C, u00127, "aunit__test_resultsB");
   u00128 : constant Version_32 := 16#c2a99f30#;
   pragma Export (C, u00128, "aunit__test_resultsS");
   u00129 : constant Version_32 := 16#e53d7b76#;
   pragma Export (C, u00129, "aunit__time_measureB");
   u00130 : constant Version_32 := 16#13de4728#;
   pragma Export (C, u00130, "aunit__time_measureS");
   u00131 : constant Version_32 := 16#603adc29#;
   pragma Export (C, u00131, "ada__strings__fixedB");
   u00132 : constant Version_32 := 16#b4492da2#;
   pragma Export (C, u00132, "ada__strings__fixedS");
   u00133 : constant Version_32 := 16#fb589256#;
   pragma Export (C, u00133, "ada__strings__searchB");
   u00134 : constant Version_32 := 16#a44727a7#;
   pragma Export (C, u00134, "ada__strings__searchS");
   u00135 : constant Version_32 := 16#20bdec6a#;
   pragma Export (C, u00135, "ada__calendarB");
   u00136 : constant Version_32 := 16#31f7bb74#;
   pragma Export (C, u00136, "ada__calendarS");
   u00137 : constant Version_32 := 16#a367ef81#;
   pragma Export (C, u00137, "system__os_primitivesB");
   u00138 : constant Version_32 := 16#13d50ef9#;
   pragma Export (C, u00138, "system__os_primitivesS");
   u00139 : constant Version_32 := 16#d9e4fe6b#;
   pragma Export (C, u00139, "system__c_timeB");
   u00140 : constant Version_32 := 16#0b4e4ceb#;
   pragma Export (C, u00140, "system__c_timeS");
   u00141 : constant Version_32 := 16#4b450624#;
   pragma Export (C, u00141, "system__os_constantsS");
   u00142 : constant Version_32 := 16#4f37e837#;
   pragma Export (C, u00142, "aunit__ioS");
   u00143 : constant Version_32 := 16#f64b89a4#;
   pragma Export (C, u00143, "ada__integer_text_ioB");
   u00144 : constant Version_32 := 16#b4dc53db#;
   pragma Export (C, u00144, "ada__integer_text_ioS");
   u00145 : constant Version_32 := 16#2170d2a2#;
   pragma Export (C, u00145, "ada__text_ioB");
   u00146 : constant Version_32 := 16#0277f011#;
   pragma Export (C, u00146, "ada__text_ioS");
   u00147 : constant Version_32 := 16#b4f41810#;
   pragma Export (C, u00147, "ada__streamsB");
   u00148 : constant Version_32 := 16#67e31212#;
   pragma Export (C, u00148, "ada__streamsS");
   u00149 : constant Version_32 := 16#05222263#;
   pragma Export (C, u00149, "system__put_imagesB");
   u00150 : constant Version_32 := 16#08866c10#;
   pragma Export (C, u00150, "system__put_imagesS");
   u00151 : constant Version_32 := 16#22b9eb9f#;
   pragma Export (C, u00151, "ada__strings__text_buffers__utilsB");
   u00152 : constant Version_32 := 16#89062ac3#;
   pragma Export (C, u00152, "ada__strings__text_buffers__utilsS");
   u00153 : constant Version_32 := 16#1cacf006#;
   pragma Export (C, u00153, "interfaces__c_streamsB");
   u00154 : constant Version_32 := 16#d07279c2#;
   pragma Export (C, u00154, "interfaces__c_streamsS");
   u00155 : constant Version_32 := 16#f74fab1c#;
   pragma Export (C, u00155, "system__file_ioB");
   u00156 : constant Version_32 := 16#72673e49#;
   pragma Export (C, u00156, "system__file_ioS");
   u00157 : constant Version_32 := 16#86c56e5a#;
   pragma Export (C, u00157, "ada__finalizationS");
   u00158 : constant Version_32 := 16#95817ed8#;
   pragma Export (C, u00158, "system__finalization_rootB");
   u00159 : constant Version_32 := 16#5bda189f#;
   pragma Export (C, u00159, "system__finalization_rootS");
   u00160 : constant Version_32 := 16#9881056b#;
   pragma Export (C, u00160, "system__file_control_blockS");
   u00161 : constant Version_32 := 16#5e511f79#;
   pragma Export (C, u00161, "ada__text_io__generic_auxB");
   u00162 : constant Version_32 := 16#d2ac8a2d#;
   pragma Export (C, u00162, "ada__text_io__generic_auxS");
   u00163 : constant Version_32 := 16#dddfe8f1#;
   pragma Export (C, u00163, "system__img_biuS");
   u00164 : constant Version_32 := 16#90812f2f#;
   pragma Export (C, u00164, "system__img_llbS");
   u00165 : constant Version_32 := 16#5eeebe35#;
   pragma Export (C, u00165, "system__img_lliS");
   u00166 : constant Version_32 := 16#e770da5d#;
   pragma Export (C, u00166, "system__img_lllbS");
   u00167 : constant Version_32 := 16#ad86ddd3#;
   pragma Export (C, u00167, "system__img_llliS");
   u00168 : constant Version_32 := 16#ed04c351#;
   pragma Export (C, u00168, "system__img_lllwS");
   u00169 : constant Version_32 := 16#ccb35a24#;
   pragma Export (C, u00169, "system__img_llwS");
   u00170 : constant Version_32 := 16#e20553c3#;
   pragma Export (C, u00170, "system__img_wiuS");
   u00171 : constant Version_32 := 16#aa0160a2#;
   pragma Export (C, u00171, "system__val_intS");
   u00172 : constant Version_32 := 16#5da6ebca#;
   pragma Export (C, u00172, "system__val_unsS");
   u00173 : constant Version_32 := 16#a5fee39b#;
   pragma Export (C, u00173, "system__val_llliS");
   u00174 : constant Version_32 := 16#1e4a2c79#;
   pragma Export (C, u00174, "system__val_llluS");
   u00175 : constant Version_32 := 16#6b6cea8f#;
   pragma Export (C, u00175, "aunit__testsS");
   u00176 : constant Version_32 := 16#b9e0ae25#;
   pragma Export (C, u00176, "system__finalization_mastersB");
   u00177 : constant Version_32 := 16#a6db6891#;
   pragma Export (C, u00177, "system__finalization_mastersS");
   u00178 : constant Version_32 := 16#35d6ef80#;
   pragma Export (C, u00178, "system__storage_poolsB");
   u00179 : constant Version_32 := 16#8e431254#;
   pragma Export (C, u00179, "system__storage_poolsS");
   u00180 : constant Version_32 := 16#3f686d0f#;
   pragma Export (C, u00180, "system__pool_globalB");
   u00181 : constant Version_32 := 16#a07c1f1e#;
   pragma Export (C, u00181, "system__pool_globalS");
   u00182 : constant Version_32 := 16#1b1d7486#;
   pragma Export (C, u00182, "system__memoryB");
   u00183 : constant Version_32 := 16#0cbcf715#;
   pragma Export (C, u00183, "system__memoryS");
   u00184 : constant Version_32 := 16#b5988c27#;
   pragma Export (C, u00184, "gnatS");
   u00185 : constant Version_32 := 16#f299cac9#;
   pragma Export (C, u00185, "gnat__source_infoS");
   u00186 : constant Version_32 := 16#bd1125e3#;
   pragma Export (C, u00186, "aunit__reporterB");
   u00187 : constant Version_32 := 16#7beb347d#;
   pragma Export (C, u00187, "aunit__reporterS");
   u00188 : constant Version_32 := 16#e99cd447#;
   pragma Export (C, u00188, "aunit__optionsS");
   u00189 : constant Version_32 := 16#e9d6512d#;
   pragma Export (C, u00189, "aunit__test_filtersB");
   u00190 : constant Version_32 := 16#9a67cba8#;
   pragma Export (C, u00190, "aunit__test_filtersS");
   u00191 : constant Version_32 := 16#6e9501f4#;
   pragma Export (C, u00191, "aunit__simple_test_casesB");
   u00192 : constant Version_32 := 16#5a323d45#;
   pragma Export (C, u00192, "aunit__simple_test_casesS");
   u00193 : constant Version_32 := 16#931654a0#;
   pragma Export (C, u00193, "gnat__tracebackB");
   u00194 : constant Version_32 := 16#c46c6d9b#;
   pragma Export (C, u00194, "gnat__tracebackS");
   u00195 : constant Version_32 := 16#2086345e#;
   pragma Export (C, u00195, "gnat__traceback__symbolicS");
   u00196 : constant Version_32 := 16#8356fb7a#;
   pragma Export (C, u00196, "system__stream_attributesB");
   u00197 : constant Version_32 := 16#5e1f8be2#;
   pragma Export (C, u00197, "system__stream_attributesS");
   u00198 : constant Version_32 := 16#4ea7f13e#;
   pragma Export (C, u00198, "system__stream_attributes__xdrB");
   u00199 : constant Version_32 := 16#14c199f1#;
   pragma Export (C, u00199, "system__stream_attributes__xdrS");
   u00200 : constant Version_32 := 16#d71ab463#;
   pragma Export (C, u00200, "system__fat_fltS");
   u00201 : constant Version_32 := 16#f128bd6e#;
   pragma Export (C, u00201, "system__fat_lfltS");
   u00202 : constant Version_32 := 16#8bf81384#;
   pragma Export (C, u00202, "system__fat_llfS");
   u00203 : constant Version_32 := 16#b61e55fe#;
   pragma Export (C, u00203, "aunit__reporter__textB");
   u00204 : constant Version_32 := 16#1676cc84#;
   pragma Export (C, u00204, "aunit__reporter__textS");
   u00205 : constant Version_32 := 16#0943a5da#;
   pragma Export (C, u00205, "system__arith_64B");
   u00206 : constant Version_32 := 16#248e545a#;
   pragma Export (C, u00206, "system__arith_64S");
   u00207 : constant Version_32 := 16#db2f770d#;
   pragma Export (C, u00207, "system__exp_intS");
   u00208 : constant Version_32 := 16#d79db92c#;
   pragma Export (C, u00208, "system__return_stackS");
   u00209 : constant Version_32 := 16#4d723195#;
   pragma Export (C, u00209, "aunit__runB");
   u00210 : constant Version_32 := 16#dc46304b#;
   pragma Export (C, u00210, "aunit__runS");
   u00211 : constant Version_32 := 16#276e73f2#;
   pragma Export (C, u00211, "aunit__test_suitesB");
   u00212 : constant Version_32 := 16#50924664#;
   pragma Export (C, u00212, "aunit__test_suitesS");
   u00213 : constant Version_32 := 16#4c5eed8b#;
   pragma Export (C, u00213, "aunit__test_casesB");
   u00214 : constant Version_32 := 16#1aa5f28d#;
   pragma Export (C, u00214, "aunit__test_casesS");
   u00215 : constant Version_32 := 16#f4df3485#;
   pragma Export (C, u00215, "continuous_testsB");
   u00216 : constant Version_32 := 16#53d4c91c#;
   pragma Export (C, u00216, "fixture_replayB");
   u00217 : constant Version_32 := 16#6b7446db#;
   pragma Export (C, u00217, "fixture_replayS");
   u00218 : constant Version_32 := 16#c3b32edd#;
   pragma Export (C, u00218, "ada__containers__helpersB");
   u00219 : constant Version_32 := 16#444c93c2#;
   pragma Export (C, u00219, "ada__containers__helpersS");
   u00220 : constant Version_32 := 16#52627794#;
   pragma Export (C, u00220, "system__atomic_countersB");
   u00221 : constant Version_32 := 16#c83084cc#;
   pragma Export (C, u00221, "system__atomic_countersS");
   u00222 : constant Version_32 := 16#63f3cfc2#;
   pragma Export (C, u00222, "ricemath_beamsB");
   u00223 : constant Version_32 := 16#bb0893c8#;
   pragma Export (C, u00223, "ricemath_beamsS");
   u00224 : constant Version_32 := 16#96b47357#;
   pragma Export (C, u00224, "ricemath_beams__floatsB");
   u00225 : constant Version_32 := 16#dd36a801#;
   pragma Export (C, u00225, "ricemath_beams__floatsS");
   u00226 : constant Version_32 := 16#e259c480#;
   pragma Export (C, u00226, "system__assertionsB");
   u00227 : constant Version_32 := 16#322b1494#;
   pragma Export (C, u00227, "system__assertionsS");
   u00228 : constant Version_32 := 16#8b2c6428#;
   pragma Export (C, u00228, "ada__assertionsB");
   u00229 : constant Version_32 := 16#cc3ec2fd#;
   pragma Export (C, u00229, "ada__assertionsS");
   u00230 : constant Version_32 := 16#8b0ace09#;
   pragma Export (C, u00230, "system__storage_pools__subpoolsB");
   u00231 : constant Version_32 := 16#50a294f1#;
   pragma Export (C, u00231, "system__storage_pools__subpoolsS");
   u00232 : constant Version_32 := 16#252fe4d9#;
   pragma Export (C, u00232, "system__storage_pools__subpools__finalizationB");
   u00233 : constant Version_32 := 16#562129f7#;
   pragma Export (C, u00233, "system__storage_pools__subpools__finalizationS");
   u00234 : constant Version_32 := 16#45cbb099#;
   pragma Export (C, u00234, "system__strings__stream_opsB");
   u00235 : constant Version_32 := 16#40062c5a#;
   pragma Export (C, u00235, "system__strings__stream_opsS");
   u00236 : constant Version_32 := 16#2611fc39#;
   pragma Export (C, u00236, "system__val_lfltS");
   u00237 : constant Version_32 := 16#0f79a52f#;
   pragma Export (C, u00237, "system__exn_lfltS");
   u00238 : constant Version_32 := 16#1b28662b#;
   pragma Export (C, u00238, "system__float_controlB");
   u00239 : constant Version_32 := 16#f4d42833#;
   pragma Export (C, u00239, "system__float_controlS");
   u00240 : constant Version_32 := 16#b82039c7#;
   pragma Export (C, u00240, "system__powten_lfltS");
   u00241 : constant Version_32 := 16#4b810764#;
   pragma Export (C, u00241, "ada__strings__unboundedB");
   u00242 : constant Version_32 := 16#850187aa#;
   pragma Export (C, u00242, "ada__strings__unboundedS");
   u00243 : constant Version_32 := 16#ec48c658#;
   pragma Export (C, u00243, "system__compare_array_unsigned_8B");
   u00244 : constant Version_32 := 16#84cef56c#;
   pragma Export (C, u00244, "system__compare_array_unsigned_8S");
   u00245 : constant Version_32 := 16#74e358eb#;
   pragma Export (C, u00245, "system__address_operationsB");
   u00246 : constant Version_32 := 16#6a1c47af#;
   pragma Export (C, u00246, "system__address_operationsS");
   u00247 : constant Version_32 := 16#c66ce239#;
   pragma Export (C, u00247, "system__img_lfltS");
   u00248 : constant Version_32 := 16#8438771b#;
   pragma Export (C, u00248, "system__img_lluS");
   u00249 : constant Version_32 := 16#1efd3382#;
   pragma Export (C, u00249, "system__img_utilB");
   u00250 : constant Version_32 := 16#6331cfb6#;
   pragma Export (C, u00250, "system__img_utilS");
   u00251 : constant Version_32 := 16#c53b860e#;
   pragma Export (C, u00251, "ricemath_beams__continuousB");
   u00252 : constant Version_32 := 16#606a8847#;
   pragma Export (C, u00252, "ricemath_beams__continuousS");
   u00253 : constant Version_32 := 16#ada8533a#;
   pragma Export (C, u00253, "ricemath_beams__searchB");
   u00254 : constant Version_32 := 16#a3664716#;
   pragma Export (C, u00254, "ricemath_beams__searchS");
   u00255 : constant Version_32 := 16#524a7328#;
   pragma Export (C, u00255, "influence_moving_testsB");
   u00256 : constant Version_32 := 16#dcaa36bb#;
   pragma Export (C, u00256, "ricemath_beams__influenceB");
   u00257 : constant Version_32 := 16#eb9f4080#;
   pragma Export (C, u00257, "ricemath_beams__influenceS");
   u00258 : constant Version_32 := 16#d21ce451#;
   pragma Export (C, u00258, "ricemath_beams__movingB");
   u00259 : constant Version_32 := 16#08728d75#;
   pragma Export (C, u00259, "ricemath_beams__movingS");
   u00260 : constant Version_32 := 16#e2555b82#;
   pragma Export (C, u00260, "search_testsB");

   --  BEGIN ELABORATION ORDER
   --  ada%s
   --  ada.characters%s
   --  ada.characters.latin_1%s
   --  interfaces%s
   --  system%s
   --  system.address_operations%s
   --  system.address_operations%b
   --  system.atomic_operations%s
   --  system.float_control%s
   --  system.float_control%b
   --  system.io%s
   --  system.io%b
   --  system.parameters%s
   --  system.parameters%b
   --  system.crtl%s
   --  interfaces.c_streams%s
   --  interfaces.c_streams%b
   --  system.powten_lflt%s
   --  system.spark%s
   --  system.spark.cut_operations%s
   --  system.spark.cut_operations%b
   --  system.storage_elements%s
   --  system.return_stack%s
   --  system.stack_checking%s
   --  system.stack_checking%b
   --  system.string_hash%s
   --  system.string_hash%b
   --  system.htable%s
   --  system.htable%b
   --  system.strings%s
   --  system.strings%b
   --  system.traceback_entries%s
   --  system.traceback_entries%b
   --  system.unsigned_types%s
   --  system.img_biu%s
   --  system.img_llb%s
   --  system.img_lllb%s
   --  system.img_lllw%s
   --  system.img_llw%s
   --  system.img_wiu%s
   --  system.wch_con%s
   --  system.wch_con%b
   --  system.wch_jis%s
   --  system.wch_jis%b
   --  system.wch_cnv%s
   --  system.wch_cnv%b
   --  system.compare_array_unsigned_8%s
   --  system.compare_array_unsigned_8%b
   --  system.exn_lflt%s
   --  system.traceback%s
   --  system.traceback%b
   --  ada.characters.handling%s
   --  system.atomic_operations.test_and_set%s
   --  system.case_util%s
   --  system.os_lib%s
   --  system.secondary_stack%s
   --  system.standard_library%s
   --  ada.exceptions%s
   --  system.exceptions_debug%s
   --  system.exceptions_debug%b
   --  system.soft_links%s
   --  system.val_util%s
   --  system.val_util%b
   --  system.val_llu%s
   --  system.val_lli%s
   --  system.wch_stw%s
   --  system.wch_stw%b
   --  ada.exceptions.last_chance_handler%s
   --  ada.exceptions.last_chance_handler%b
   --  ada.exceptions.traceback%s
   --  ada.exceptions.traceback%b
   --  system.address_image%s
   --  system.address_image%b
   --  system.bit_ops%s
   --  system.bit_ops%b
   --  system.bounded_strings%s
   --  system.bounded_strings%b
   --  system.case_util%b
   --  system.exception_table%s
   --  system.exception_table%b
   --  ada.containers%s
   --  ada.io_exceptions%s
   --  ada.numerics%s
   --  ada.numerics.big_numbers%s
   --  ada.strings%s
   --  ada.strings.maps%s
   --  ada.strings.maps%b
   --  ada.strings.maps.constants%s
   --  interfaces.c%s
   --  interfaces.c%b
   --  system.atomic_primitives%s
   --  system.atomic_primitives%b
   --  system.exceptions%s
   --  system.exceptions.machine%s
   --  system.exceptions.machine%b
   --  ada.characters.handling%b
   --  system.atomic_operations.test_and_set%b
   --  system.exception_traces%s
   --  system.exception_traces%b
   --  system.img_int%s
   --  system.img_uns%s
   --  system.memory%s
   --  system.memory%b
   --  system.mmap%s
   --  system.mmap.os_interface%s
   --  system.mmap%b
   --  system.mmap.unix%s
   --  system.mmap.os_interface%b
   --  system.object_reader%s
   --  system.object_reader%b
   --  system.dwarf_lines%s
   --  system.dwarf_lines%b
   --  system.os_lib%b
   --  system.secondary_stack%b
   --  system.soft_links.initialize%s
   --  system.soft_links.initialize%b
   --  system.soft_links%b
   --  system.standard_library%b
   --  system.traceback.symbolic%s
   --  system.traceback.symbolic%b
   --  ada.exceptions%b
   --  ada.assertions%s
   --  ada.assertions%b
   --  ada.strings.search%s
   --  ada.strings.search%b
   --  ada.strings.fixed%s
   --  ada.strings.fixed%b
   --  ada.strings.utf_encoding%s
   --  ada.strings.utf_encoding%b
   --  ada.strings.utf_encoding.strings%s
   --  ada.strings.utf_encoding.strings%b
   --  ada.strings.utf_encoding.wide_strings%s
   --  ada.strings.utf_encoding.wide_strings%b
   --  ada.strings.utf_encoding.wide_wide_strings%s
   --  ada.strings.utf_encoding.wide_wide_strings%b
   --  ada.tags%s
   --  ada.tags%b
   --  ada.strings.text_buffers%s
   --  ada.strings.text_buffers%b
   --  ada.strings.text_buffers.utils%s
   --  ada.strings.text_buffers.utils%b
   --  gnat%s
   --  gnat.source_info%s
   --  system.arith_64%s
   --  system.arith_64%b
   --  system.atomic_counters%s
   --  system.atomic_counters%b
   --  system.fat_flt%s
   --  system.fat_lflt%s
   --  system.fat_llf%s
   --  system.os_constants%s
   --  system.c_time%s
   --  system.c_time%b
   --  system.os_primitives%s
   --  system.os_primitives%b
   --  system.put_images%s
   --  system.put_images%b
   --  ada.streams%s
   --  ada.streams%b
   --  system.file_control_block%s
   --  system.finalization_root%s
   --  system.finalization_root%b
   --  ada.finalization%s
   --  ada.containers.helpers%s
   --  ada.containers.helpers%b
   --  system.file_io%s
   --  system.file_io%b
   --  system.storage_pools%s
   --  system.storage_pools%b
   --  system.finalization_masters%s
   --  system.finalization_masters%b
   --  system.storage_pools.subpools%s
   --  system.storage_pools.subpools.finalization%s
   --  system.storage_pools.subpools.finalization%b
   --  system.storage_pools.subpools%b
   --  system.stream_attributes%s
   --  system.stream_attributes.xdr%s
   --  system.stream_attributes.xdr%b
   --  system.stream_attributes%b
   --  ada.strings.unbounded%s
   --  ada.strings.unbounded%b
   --  system.val_lflt%s
   --  system.val_lllu%s
   --  system.val_llli%s
   --  system.val_uns%s
   --  system.val_int%s
   --  ada.calendar%s
   --  ada.calendar%b
   --  ada.text_io%s
   --  ada.text_io%b
   --  ada.text_io.generic_aux%s
   --  ada.text_io.generic_aux%b
   --  gnat.traceback%s
   --  gnat.traceback%b
   --  gnat.traceback.symbolic%s
   --  system.assertions%s
   --  system.assertions%b
   --  system.exp_int%s
   --  system.img_lli%s
   --  system.img_llli%s
   --  ada.integer_text_io%s
   --  ada.integer_text_io%b
   --  system.img_llu%s
   --  system.img_util%s
   --  system.img_util%b
   --  system.img_lflt%s
   --  system.pool_global%s
   --  system.pool_global%b
   --  system.strings.stream_ops%s
   --  system.strings.stream_ops%b
   --  ada_containers%s
   --  aunit%s
   --  aunit.memory%s
   --  aunit.memory%b
   --  aunit%b
   --  aunit.io%s
   --  aunit.memory.utils%s
   --  aunit.memory.utils%b
   --  ada_containers.aunit_lists%s
   --  ada_containers.aunit_lists%b
   --  aunit.tests%s
   --  aunit.time_measure%s
   --  aunit.time_measure%b
   --  aunit.test_results%s
   --  aunit.test_results%b
   --  aunit.assertions%s
   --  aunit.assertions%b
   --  aunit.test_filters%s
   --  aunit.options%s
   --  aunit.simple_test_cases%s
   --  aunit.simple_test_cases%b
   --  aunit.test_filters%b
   --  aunit.reporter%s
   --  aunit.reporter%b
   --  aunit.reporter.text%s
   --  aunit.reporter.text%b
   --  aunit.test_cases%s
   --  aunit.test_cases%b
   --  aunit.test_suites%s
   --  aunit.test_suites%b
   --  aunit.run%s
   --  aunit.run%b
   --  ricemath_beams%s
   --  ricemath_beams%b
   --  ricemath_beams.floats%s
   --  ricemath_beams.floats%b
   --  fixture_replay%s
   --  fixture_replay%b
   --  ricemath_beams.influence%s
   --  ricemath_beams.influence%b
   --  ricemath_beams.moving%s
   --  ricemath_beams.moving%b
   --  influence_moving_tests%b
   --  ricemath_beams.search%s
   --  ricemath_beams.search%b
   --  ricemath_beams.continuous%s
   --  ricemath_beams.continuous%b
   --  continuous_tests%b
   --  search_tests%b
   --  test_main%b
   --  END ELABORATION ORDER

end ada_main;
