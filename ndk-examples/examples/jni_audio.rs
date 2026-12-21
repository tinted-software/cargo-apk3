use android_activity::AndroidApp;
use jni::{jni_sig, jni_str};

#[no_mangle]
fn android_main(_app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    enumerate_audio_devices().unwrap();
}

const GET_DEVICES_OUTPUTS: jni::sys::jint = 2;

fn enumerate_audio_devices() -> Result<(), Box<dyn std::error::Error>> {
    // Create a VM for executing Java calls
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) };
    vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let context = unsafe { jni::objects::JObject::from_raw(env, ctx.context().cast()) };

        // Query the global Audio Service
        let class_ctxt = env.find_class(jni_str!("android/content/Context"))?;
        let audio_service = env.get_static_field(
            class_ctxt,
            jni_str!("AUDIO_SERVICE"),
            jni_sig!("Ljava/lang/String;"),
        )?;

        let audio_manager = env
            .call_method(
                context,
                jni_str!("getSystemService"),
                // JNI type signature needs to be derived from the Java API
                // (ArgTys)ResultTy
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[(&audio_service).into()],
            )?
            .l()?;

        // Enumerate output devices
        let devices = env.call_method(
            audio_manager,
            jni_str!("getDevices"),
            jni_sig!("(I)[Landroid/media/AudioDeviceInfo;"),
            &[GET_DEVICES_OUTPUTS.into()],
        )?;

        println!("-- Output Audio Devices --");

        let device_array = env.cast_local::<jni::objects::JObjectArray>(devices.l()?)?;
        let len = device_array.len(env)?;
        for i in 0..len {
            let device = device_array.get_element(env, i)?;

            // Collect device information
            // See https://developer.android.com/reference/android/media/AudioDeviceInfo
            let product_name: String = {
                let name = env.call_method(
                    &device,
                    jni_str!("getProductName"),
                    jni_sig!("()Ljava/lang/CharSequence;"),
                    &[],
                )?;
                let name = env.call_method(
                    name.l()?,
                    jni_str!("toString"),
                    jni_sig!("()Ljava/lang/String;"),
                    &[],
                )?;
                let jstr = env.cast_local::<jni::objects::JString>(name.l()?)?;
                jstr.try_to_string(env)?
            };
            let id = env
                .call_method(&device, jni_str!("getId"), jni_sig!("()I"), &[])?
                .i()?;
            let ty = env
                .call_method(&device, jni_str!("getType"), jni_sig!("()I"), &[])?
                .i()?;

            let sample_rates = {
                let sample_array_obj = env
                    .call_method(&device, jni_str!("getSampleRates"), jni_sig!("()[I"), &[])?
                    .l()?;
                let sample_array = env.cast_local::<jni::objects::JIntArray>(sample_array_obj)?;

                let len = sample_array.len(env)?;
                let mut sample_rates = vec![0; len];
                sample_array.get_region(env, 0, &mut sample_rates)?;
            };

            println!("Device {product_name}: Id {id}, Type {ty}");
            println!("sample rates: {sample_rates:#?}");
        }

        Ok(())
    })?;

    Ok(())
}
