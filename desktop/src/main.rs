use rjvm_core::{
    Class, Context, Jar, JvmString, MethodDescriptor, Object, ResourceLoadSource, Value,
};
use rjvm_globals::{
    GLOBALS_BASE_JAR, GLOBALS_COMPILER_JAR, GLOBALS_DESKTOP_JAR, native_impl as base_native_impl,
};

mod loader_backend;
mod native_impl;

use std::env;
use std::fs;

enum FileType {
    Class,
    // If `main_class` is `None`, use the main class specified in the manifest;
    // if it's `Some`, use that value, regardless of what the manifest specifies
    Jar { main_class: Option<String> },
    Unknown,
}

fn get_main_class_from_manifest(manifest_data: Vec<u8>) -> Option<String> {
    let stringified_data = String::from_utf8_lossy(&manifest_data);

    let headers = stringified_data.split("\r\n");

    let mut main_class = None;
    for header in headers {
        let split_once = header.split_once(": ");
        if let Some((before, after)) = split_once {
            if before == "Main-Class" {
                main_class = Some(after.to_string());
            }
        }
    }

    // Main class is specified with `.` delimiter, but we want `/` delimiter
    main_class.map(|c| c.replace('.', "/").to_string())
}

struct PassedOptions {
    file_type: FileType,
    file_name: String,

    linked_jars: Vec<String>,
    linked_bootstrap_jars: Vec<String>,
    load_globals: bool,

    gc_threshold: Option<u32>,

    program_args: Vec<String>,
}

impl PassedOptions {
    fn from_args(args: Vec<String>) -> Result<Option<Self>, String> {
        if args.len() < 2 {
            return Ok(None);
        }

        if args[1] == "--help" {
            return Ok(None);
        }

        let mut file_type = FileType::Unknown;
        let mut file_name = None;
        let mut linked_jars = Vec::new();
        let mut linked_bootstrap_jars = Vec::new();
        let mut load_globals = true;
        let mut gc_threshold = None;
        let mut program_args = Vec::new();

        let mut started_args = false;

        let mut i = 1;
        while i < args.len() {
            let arg = &args[i];

            if started_args {
                program_args.push(arg.clone());
            } else {
                // We haven't started receiving program arguments yet; we still
                // have to handle the file being loaded
                if arg == "--jar" {
                    if i + 1 >= args.len() {
                        return Err("--jar flag requires a file".to_string());
                    }

                    file_type = FileType::Jar { main_class: None };
                    file_name = Some(args[i + 1].clone());

                    i += 1;

                    started_args = true;
                } else if arg == "--jar-with-main" {
                    if i + 2 >= args.len() {
                        return Err(
                            "--jar-with-main flag requires a file and main class name".to_string()
                        );
                    }

                    // Main class is specified with `.` delimiter, but we want
                    // `/` delimiter
                    let main_class = args[i + 2].replace('.', "/").to_string();

                    file_type = FileType::Jar {
                        main_class: Some(main_class),
                    };
                    file_name = Some(args[i + 1].clone());

                    i += 2;

                    started_args = true;
                } else if arg == "--link" {
                    if i + 1 >= args.len() {
                        return Err("--link flag requires a file".to_string());
                    }

                    linked_jars.push(args[i + 1].clone());

                    i += 1;
                } else if arg == "--link-bootstrap" {
                    if i + 1 >= args.len() {
                        return Err("--link-bootstrap flag requires a file".to_string());
                    }

                    linked_bootstrap_jars.push(args[i + 1].clone());

                    i += 1;
                } else if arg == "--no-globals" {
                    load_globals = false;
                } else if arg == "--gc-threshold" {
                    if i + 1 >= args.len() {
                        return Err("--gc-threshold flag requires a gc threshold".to_string());
                    }

                    let Ok(parsed) = args[i + 1].parse::<u32>() else {
                        return Err("--gc-threshold requires a numerical gc threshold".to_string());
                    };

                    gc_threshold = Some(parsed);

                    i += 1;
                } else if arg.starts_with("--") {
                    return Err(format!("Unknown flag {}", arg));
                } else {
                    file_type = FileType::Class;
                    file_name = Some(arg.clone());

                    started_args = true;
                }
            }

            i += 1;
        }

        if let Some(file_name) = file_name {
            Ok(Some(Self {
                file_type,
                file_name,
                linked_jars,
                linked_bootstrap_jars,
                load_globals,
                gc_threshold,
                program_args,
            }))
        } else {
            return Err("No class or JAR file provided".to_string());
        }
    }
}

fn init_main_class(context: &Context, options: &PassedOptions) -> Result<Class, String> {
    let class_name = match &options.file_type {
        FileType::Class => {
            context
                .system_loader()
                .add_source(ResourceLoadSource::FileSystem);

            options.file_name.replace('.', "/")
        }
        FileType::Jar { main_class } => {
            let read_file = match fs::read(&options.file_name) {
                Ok(data) => data,
                Err(error) => {
                    return Err(format!("Failed to read main JAR: {}\n", error.to_string()));
                }
            };

            let manifest_name = "META-INF/MANIFEST.MF".to_string();

            let jar_data =
                Jar::from_bytes(context.gc_ctx(), read_file).expect("Invalid jar file passed");
            context.add_system_jar(jar_data);

            let main_class_name = if let Some(main_class) = main_class {
                Some(main_class.clone())
            } else {
                let has_manifest = jar_data.has_file(&manifest_name);
                if !has_manifest {
                    return Err("Cannot execute JAR file without MANIFEST.MF file\n".to_string());
                }

                let manifest_data = jar_data
                    .read_file(manifest_name)
                    .expect("MANIFEST should read");

                get_main_class_from_manifest(manifest_data)
            };

            if let Some(main_class_name) = main_class_name {
                main_class_name
            } else {
                return Err("Cannot execute JAR file without main class specified\n".to_string());
            }
        }
        _ => unreachable!(),
    };

    let class_name = JvmString::new(context.gc_ctx(), class_name);

    let main_class = context
        .system_loader()
        .lookup_class(context, class_name)
        .map_err(|error| error.display(context))?;

    Ok(main_class)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let program_name = args[0].clone();

    let options = match PassedOptions::from_args(args) {
        Ok(Some(opts)) => opts,
        Ok(None) => {
            println!("Run as {program_name} [link options] [options] [args]
or as {program_name} [link options] MyClass [args]

Options:
--help: Show this message
--jar file.jar: Run a JAR file instead of a class file
--jar-with-main file.jar com.example.MainClass: Run a JAR file with an explicitly specified main class

Link options:
--link library.jar: Load a JAR file when loading this code (add it to classpath)
--link-bootstrap rt.jar: Load this JAR file alongside the bootstrap classes
--no-globals: (advanced option) Don't load any builtin global classes

Advanced options:
--gc-threshold: Set the GC threshold used by the VM");
            return;
        }
        Err(error) => {
            eprintln!("{}", error);
            return;
        }
    };

    // Initialize JVM
    let loader = loader_backend::DesktopLoaderBackend::new();
    Context::init(Box::new(loader));

    Context::with(|context| {
        if let Some(gc_threshold) = options.gc_threshold {
            context.set_gc_threshold(gc_threshold);
        }

        // Load globals
        if options.load_globals {
            let globals_base_jar = Jar::from_bytes(context.gc_ctx(), GLOBALS_BASE_JAR.to_vec())
                .expect("Builtin globals should be valid");
            context.add_bootstrap_jar(globals_base_jar);

            let globals_compiler_jar =
                Jar::from_bytes(context.gc_ctx(), GLOBALS_COMPILER_JAR.to_vec())
                    .expect("Builtin globals should be valid");
            context.add_bootstrap_jar(globals_compiler_jar);

            let globals_desktop_jar =
                Jar::from_bytes(context.gc_ctx(), GLOBALS_DESKTOP_JAR.to_vec())
                    .expect("Builtin globals should be valid");
            context.add_bootstrap_jar(globals_desktop_jar);

            base_native_impl::register_native_mappings(&context);
            native_impl::register_native_mappings(&context);
        }

        // Load linked bootstrap JARs
        for linked_jar_name in &options.linked_bootstrap_jars {
            let jar_data = match fs::read(linked_jar_name) {
                Ok(data) => data,
                Err(error) => {
                    eprintln!("Failed to read linked bootstrap JAR: {}", error.to_string());
                    return;
                }
            };

            let linked_jar = Jar::from_bytes(context.gc_ctx(), jar_data);

            if let Ok(linked_jar) = linked_jar {
                context.add_bootstrap_jar(linked_jar);
            } else {
                eprintln!(
                    "Linked bootstrap JAR \"{}\" was not a valid JAR",
                    linked_jar_name
                );
                return;
            }
        }

        // We can't do this after the "Load globals" stage because the user could
        // have passed `--no-globals --link-bootstrap rt.jar`; we have to do it now
        context.load_builtins();

        // Load linked JARs
        for linked_jar_name in &options.linked_jars {
            let jar_data = match fs::read(linked_jar_name) {
                Ok(data) => data,
                Err(error) => {
                    eprintln!("Failed to read linked JAR: {}", error.to_string());
                    return;
                }
            };

            let linked_jar = Jar::from_bytes(context.gc_ctx(), jar_data);

            if let Ok(linked_jar) = linked_jar {
                context.add_system_jar(linked_jar);
            } else {
                eprintln!("Linked JAR \"{}\" was not a valid JAR", linked_jar_name);
                return;
            }
        }

        // Load the main class from options
        let main_class = match init_main_class(&context, &options) {
            Ok(main_class) => main_class,
            Err(error_msg) => {
                eprint!("Error while loading main class: {}", error_msg);
                return;
            }
        };

        // Load program args
        let mut program_args = Vec::new();
        for arg in options.program_args {
            let utf16_encoded = arg.encode_utf16().collect::<Box<_>>();

            let string = context.create_string(&utf16_encoded);

            program_args.push(Some(string));
        }

        let string_class = context.builtins().java_lang_string;
        let args_array = Value::Object(Some(Object::obj_array(
            &context,
            string_class,
            program_args.into_boxed_slice(),
        )));

        // Call main method
        let main_name = JvmString::new(context.gc_ctx(), "main".to_string());
        let main_descriptor_name =
            JvmString::new(context.gc_ctx(), "([Ljava/lang/String;)V".to_string());

        let main_descriptor = MethodDescriptor::from_string(&context, main_descriptor_name)
            .expect("Valid descriptor");

        let method_idx = main_class
            .static_method_vtable()
            .lookup((main_name, main_descriptor));

        if let Some(method_idx) = method_idx {
            let method = main_class.get_static_method(method_idx);
            let result = context.exec_method(method, &[args_array]);

            if let Err(error) = result {
                eprint!("Error while running main: {}", error.display(&context));
            }
        } else {
            eprintln!(
                "Class {} has no `void main(String[] args)` method",
                main_class.dot_name()
            );
        }
    });

    // SAFETY: The program terminates here.
    unsafe {
        Context::clear();
    }
}
