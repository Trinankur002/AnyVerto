//! Native Windows 11 `IExplorerCommand` COM shell extension DLL for AnyVerto.
//!
//! Enables `"Convert to..."` directly on the **primary Windows 11 context menu** when
//! registered via AnyVerto's Sparse Package (`packaging/sparse/AppxManifest.xml`).
//! Supports single-file and large multi-file selections (including spaces & Unicode paths)
//! by resolving `anyverto-ui.exe` beside this DLL and launching it without a console window.
//!
//! Zero external crate dependencies; COM vtable layouts verified against Windows SDK 10.0.26100.0
//! (`ShObjIdl_core.h`).

#![cfg_attr(not(test), allow(non_snake_case, non_camel_case_types))]

#[cfg(windows)]
#[allow(clippy::upper_case_acronyms, non_snake_case, non_camel_case_types)]
mod win {
    use core::ffi::c_void;
    use core::ptr;
    use core::sync::atomic::{AtomicI32, AtomicU32, Ordering};
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    type HRESULT = i32;
    type ULONG = u32;
    type BOOL = i32;
    type DWORD = u32;
    type HMODULE = *mut c_void;
    type LPWSTR = *mut u16;
    type LPCWSTR = *const u16;
    type HANDLE = *mut c_void;

    const S_OK: HRESULT = 0;
    const S_FALSE: HRESULT = 1;
    const E_NOINTERFACE: HRESULT = 0x8000_4002u32 as i32;
    const E_POINTER: HRESULT = 0x8000_4003u32 as i32;
    const E_FAIL: HRESULT = 0x8000_4005u32 as i32;
    const E_NOTIMPL: HRESULT = 0x8000_4001u32 as i32;
    const E_OUTOFMEMORY: HRESULT = 0x8007_000Eu32 as i32;
    const CLASS_E_CLASSNOTAVAILABLE: HRESULT = 0x8004_0111u32 as i32;
    const CLASS_E_NOAGGREGATION: HRESULT = 0x8004_0110u32 as i32;
    const DLL_PROCESS_ATTACH: DWORD = 1;

    const ECS_ENABLED: u32 = 0;
    const ECS_HIDDEN: u32 = 2;
    const ECF_DEFAULT: u32 = 0;
    const SIGDN_FILESYSPATH: i32 = 0x8005_8000u32 as i32;
    const CREATE_NO_WINDOW: DWORD = 0x0800_0000;
    const MAX_CMDLINE_CHARS: usize = 30_000;

    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct GUID {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    // {A9F3B210-6C4E-4D8B-91A2-7E3F5C8D2B41}
    pub const CLSID_ANYVERTO_EXPLORER_COMMAND: GUID = GUID {
        data1: 0xA9F3_B210,
        data2: 0x6C4E,
        data3: 0x4D8B,
        data4: [0x91, 0xA2, 0x7E, 0x3F, 0x5C, 0x8D, 0x2B, 0x41],
    };

    // {00000000-0000-0000-C000-000000000046}
    const IID_IUNKNOWN: GUID = GUID {
        data1: 0x0000_0000,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    // {00000001-0000-0000-C000-000000000046}
    const IID_ICLASS_FACTORY: GUID = GUID {
        data1: 0x0000_0001,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    // {A08CE4D0-FA25-44AB-B57C-C7B1C323E0B9}
    const IID_IEXPLORER_COMMAND: GUID = GUID {
        data1: 0xA08C_E4D0,
        data2: 0xFA25,
        data3: 0x44AB,
        data4: [0xB5, 0x7C, 0xC7, 0xB1, 0xC3, 0x23, 0xE0, 0xB9],
    };

    #[repr(C)]
    struct STARTUPINFOW {
        cb: DWORD,
        lp_reserved: LPWSTR,
        lp_desktop: LPWSTR,
        lp_title: LPWSTR,
        dw_x: DWORD,
        dw_y: DWORD,
        dw_x_size: DWORD,
        dw_y_size: DWORD,
        dw_x_count_chars: DWORD,
        dw_y_count_chars: DWORD,
        dw_fill_attribute: DWORD,
        dw_flags: DWORD,
        w_show_window: u16,
        cb_reserved2: u16,
        lp_reserved2: *mut u8,
        h_std_input: HANDLE,
        h_std_output: HANDLE,
        h_std_error: HANDLE,
    }

    #[repr(C)]
    struct PROCESS_INFORMATION {
        h_process: HANDLE,
        h_thread: HANDLE,
        dw_process_id: DWORD,
        dw_thread_id: DWORD,
    }

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoTaskMemAlloc(cb: usize) -> *mut c_void;
        fn CoTaskMemFree(pv: *mut c_void);
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleFileNameW(hmodule: HMODULE, filename: LPWSTR, size: DWORD) -> DWORD;
        fn CreateProcessW(
            app_name: LPCWSTR,
            cmd_line: LPWSTR,
            proc_attrs: *const c_void,
            thread_attrs: *const c_void,
            inherit_handles: BOOL,
            creation_flags: DWORD,
            env: *const c_void,
            cur_dir: LPCWSTR,
            startup_info: *const STARTUPINFOW,
            proc_info: *mut PROCESS_INFORMATION,
        ) -> BOOL;
        fn CloseHandle(handle: HANDLE) -> BOOL;
    }

    // ── COM Input Interfaces (IShellItem / IShellItemArray) ───────────────────

    #[repr(C)]
    struct IShellItemVtbl {
        query_interface: usize,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut IShellItem) -> ULONG,
        bind_to_handler: usize,
        get_parent: usize,
        get_display_name: unsafe extern "system" fn(*mut IShellItem, i32, *mut LPWSTR) -> HRESULT,
        get_attributes: usize,
        compare: usize,
    }

    #[repr(C)]
    struct IShellItem {
        lp_vtbl: *const IShellItemVtbl,
    }

    #[repr(C)]
    struct IShellItemArrayVtbl {
        query_interface: usize,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut IShellItemArray) -> ULONG,
        bind_to_handler: usize,
        get_property_store: usize,
        get_property_description_list: usize,
        get_attributes: usize,
        get_count: unsafe extern "system" fn(*mut IShellItemArray, *mut DWORD) -> HRESULT,
        get_item_at:
            unsafe extern "system" fn(*mut IShellItemArray, DWORD, *mut *mut IShellItem) -> HRESULT,
        enum_items: usize,
    }

    #[repr(C)]
    struct IShellItemArray {
        lp_vtbl: *const IShellItemArrayVtbl,
    }

    // ── Global Module State ───────────────────────────────────────────────────

    static G_HMODULE: AtomicI32 = AtomicI32::new(0);
    static G_HMODULE_HI: AtomicI32 = AtomicI32::new(0);
    static G_LOCK_COUNT: AtomicU32 = AtomicU32::new(0);
    static G_OBJ_COUNT: AtomicU32 = AtomicU32::new(0);

    fn store_hmodule(h: HMODULE) {
        let val = h as usize as u64;
        G_HMODULE.store((val & 0xFFFF_FFFF) as i32, Ordering::Release);
        G_HMODULE_HI.store(((val >> 32) & 0xFFFF_FFFF) as i32, Ordering::Release);
    }

    fn load_hmodule() -> HMODULE {
        let lo = G_HMODULE.load(Ordering::Acquire) as u32 as u64;
        let hi = G_HMODULE_HI.load(Ordering::Acquire) as u32 as u64;
        ((hi << 32) | lo) as usize as HMODULE
    }

    fn alloc_co_task_wide(s: &str) -> LPWSTR {
        let wide: Vec<u16> = OsStr::new(s).encode_wide().chain(Some(0)).collect();
        let byte_len = wide.len() * 2;
        let buf = unsafe { CoTaskMemAlloc(byte_len) as LPWSTR };
        if !buf.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(wide.as_ptr(), buf, wide.len());
            }
        }
        buf
    }

    fn resolve_exe_beside_dll() -> Option<PathBuf> {
        let mut buf = vec![0u16; 32768];
        let len = unsafe { GetModuleFileNameW(load_hmodule(), buf.as_mut_ptr(), buf.len() as u32) };
        if len == 0 || len as usize >= buf.len() {
            return None;
        }
        let dll_path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
        let dir = dll_path.parent()?;
        Some(dir.join("anyverto-ui.exe"))
    }

    /// Quotes an argument following Win32 `CommandLineToArgvW` rules (handles spaces, quotes,
    /// trailing backslashes, and Unicode paths safely).
    pub(crate) fn quote_win32_arg(arg: &str) -> String {
        let mut out = String::with_capacity(arg.len() + 2);
        out.push('"');
        let mut backslashes = 0usize;
        for ch in arg.chars() {
            if ch == '\\' {
                backslashes += 1;
            } else if ch == '"' {
                for _ in 0..(backslashes * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                backslashes = 0;
            } else {
                for _ in 0..backslashes {
                    out.push('\\');
                }
                backslashes = 0;
                out.push(ch);
            }
        }
        for _ in 0..(backslashes * 2) {
            out.push('\\');
        }
        out.push('"');
        out
    }

    unsafe fn collect_selected_paths(items: *mut IShellItemArray) -> Vec<String> {
        if items.is_null() {
            return Vec::new();
        }
        let mut count: DWORD = 0;
        let get_count = unsafe { (*(*items).lp_vtbl).get_count };
        if unsafe { get_count(items, &mut count) } < 0 || count == 0 {
            return Vec::new();
        }
        let get_item_at = unsafe { (*(*items).lp_vtbl).get_item_at };
        let mut out = Vec::with_capacity((count as usize).min(1024));
        for i in 0..count {
            let mut item: *mut IShellItem = ptr::null_mut();
            if unsafe { get_item_at(items, i, &mut item) } < 0 || item.is_null() {
                continue;
            }
            let get_display_name = unsafe { (*(*item).lp_vtbl).get_display_name };
            let mut pwstr: LPWSTR = ptr::null_mut();
            if unsafe { get_display_name(item, SIGDN_FILESYSPATH, &mut pwstr) } >= 0
                && !pwstr.is_null()
            {
                let mut len = 0usize;
                unsafe {
                    while *pwstr.add(len) != 0 {
                        len += 1;
                    }
                    let slice = core::slice::from_raw_parts(pwstr, len);
                    out.push(String::from_utf16_lossy(slice));
                    CoTaskMemFree(pwstr.cast());
                }
            }
            let release = unsafe { (*(*item).lp_vtbl).release };
            unsafe {
                release(item);
            }
        }
        out
    }

    fn spawn_anyverto_with_paths(exe_path: &Path, paths: &[String]) -> bool {
        if paths.is_empty() || !exe_path.exists() {
            return false;
        }
        let exe_str = exe_path.to_string_lossy();
        let exe_quoted = quote_win32_arg(&exe_str);
        let exe_wide: Vec<u16> = OsStr::new(&*exe_str).encode_wide().chain(Some(0)).collect();
        let cur_dir_wide: Option<Vec<u16>> = exe_path
            .parent()
            .map(|p| p.as_os_str().encode_wide().chain(Some(0)).collect());

        let mut ok_any = false;
        let mut batch = exe_quoted.clone();
        let mut batch_has_arg = false;

        let flush_batch = |cmd_str: &str| -> bool {
            let mut cmd_wide: Vec<u16> = OsStr::new(cmd_str).encode_wide().chain(Some(0)).collect();
            let mut si: STARTUPINFOW = unsafe { core::mem::zeroed() };
            si.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;
            let mut pi: PROCESS_INFORMATION = unsafe { core::mem::zeroed() };
            let cur_ptr = cur_dir_wide.as_ref().map_or(ptr::null(), |v| v.as_ptr());
            let ok = unsafe {
                CreateProcessW(
                    exe_wide.as_ptr(),
                    cmd_wide.as_mut_ptr(),
                    ptr::null(),
                    ptr::null(),
                    0,
                    CREATE_NO_WINDOW,
                    ptr::null(),
                    cur_ptr,
                    &si,
                    &mut pi,
                )
            };
            if ok != 0 {
                unsafe {
                    if !pi.h_thread.is_null() {
                        CloseHandle(pi.h_thread);
                    }
                    if !pi.h_process.is_null() {
                        CloseHandle(pi.h_process);
                    }
                }
                true
            } else {
                false
            }
        };

        for path in paths {
            let quoted = quote_win32_arg(path);
            if batch_has_arg && batch.len() + 1 + quoted.len() > MAX_CMDLINE_CHARS {
                if flush_batch(&batch) {
                    ok_any = true;
                }
                batch.clear();
                batch.push_str(&exe_quoted);
            }
            batch.push(' ');
            batch.push_str(&quoted);
            batch_has_arg = true;
        }
        if batch_has_arg && flush_batch(&batch) {
            ok_any = true;
        }
        ok_any
    }

    // ── IExplorerCommand Implementation ───────────────────────────────────────

    #[repr(C)]
    struct IExplorerCommandVtbl {
        query_interface: unsafe extern "system" fn(
            *mut AnyVertoCommand,
            *const GUID,
            *mut *mut c_void,
        ) -> HRESULT,
        add_ref: unsafe extern "system" fn(*mut AnyVertoCommand) -> ULONG,
        release: unsafe extern "system" fn(*mut AnyVertoCommand) -> ULONG,
        get_title: unsafe extern "system" fn(
            *mut AnyVertoCommand,
            *mut IShellItemArray,
            *mut LPWSTR,
        ) -> HRESULT,
        get_icon: unsafe extern "system" fn(
            *mut AnyVertoCommand,
            *mut IShellItemArray,
            *mut LPWSTR,
        ) -> HRESULT,
        get_tool_tip: unsafe extern "system" fn(
            *mut AnyVertoCommand,
            *mut IShellItemArray,
            *mut LPWSTR,
        ) -> HRESULT,
        get_canonical_name: unsafe extern "system" fn(*mut AnyVertoCommand, *mut GUID) -> HRESULT,
        get_state: unsafe extern "system" fn(
            *mut AnyVertoCommand,
            *mut IShellItemArray,
            BOOL,
            *mut u32,
        ) -> HRESULT,
        invoke: unsafe extern "system" fn(
            *mut AnyVertoCommand,
            *mut IShellItemArray,
            *mut c_void,
        ) -> HRESULT,
        get_flags: unsafe extern "system" fn(*mut AnyVertoCommand, *mut u32) -> HRESULT,
        enum_sub_commands:
            unsafe extern "system" fn(*mut AnyVertoCommand, *mut *mut c_void) -> HRESULT,
    }

    #[repr(C)]
    struct AnyVertoCommand {
        lp_vtbl: *const IExplorerCommandVtbl,
        ref_count: AtomicU32,
    }

    static COMMAND_VTBL: IExplorerCommandVtbl = IExplorerCommandVtbl {
        query_interface: cmd_query_interface,
        add_ref: cmd_add_ref,
        release: cmd_release,
        get_title: cmd_get_title,
        get_icon: cmd_get_icon,
        get_tool_tip: cmd_get_tool_tip,
        get_canonical_name: cmd_get_canonical_name,
        get_state: cmd_get_state,
        invoke: cmd_invoke,
        get_flags: cmd_get_flags,
        enum_sub_commands: cmd_enum_sub_commands,
    };

    unsafe extern "system" fn cmd_query_interface(
        this: *mut AnyVertoCommand,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        unsafe { *ppv = ptr::null_mut() };
        if riid.is_null() {
            return E_NOINTERFACE;
        }
        let iid = unsafe { *riid };
        if iid == IID_IUNKNOWN || iid == IID_IEXPLORER_COMMAND {
            unsafe {
                *ppv = this.cast();
                cmd_add_ref(this);
            }
            return S_OK;
        }
        E_NOINTERFACE
    }

    unsafe extern "system" fn cmd_add_ref(this: *mut AnyVertoCommand) -> ULONG {
        unsafe { (*this).ref_count.fetch_add(1, Ordering::Relaxed) + 1 }
    }

    unsafe extern "system" fn cmd_release(this: *mut AnyVertoCommand) -> ULONG {
        let prev = unsafe { (*this).ref_count.fetch_sub(1, Ordering::Release) };
        if prev == 1 {
            core::sync::atomic::fence(Ordering::Acquire);
            unsafe {
                drop(Box::from_raw(this));
            }
            G_OBJ_COUNT.fetch_sub(1, Ordering::Release);
            return 0;
        }
        prev - 1
    }

    unsafe extern "system" fn cmd_get_title(
        _this: *mut AnyVertoCommand,
        _items: *mut IShellItemArray,
        ppsz_name: *mut LPWSTR,
    ) -> HRESULT {
        if ppsz_name.is_null() {
            return E_POINTER;
        }
        let ptr = alloc_co_task_wide("Convert to...");
        if ptr.is_null() {
            return E_OUTOFMEMORY;
        }
        unsafe { *ppsz_name = ptr };
        S_OK
    }

    unsafe extern "system" fn cmd_get_icon(
        _this: *mut AnyVertoCommand,
        _items: *mut IShellItemArray,
        ppsz_icon: *mut LPWSTR,
    ) -> HRESULT {
        if ppsz_icon.is_null() {
            return E_POINTER;
        }
        let Some(exe) = resolve_exe_beside_dll() else {
            return E_FAIL;
        };
        let icon_spec = format!("{},0", exe.to_string_lossy());
        let ptr = alloc_co_task_wide(&icon_spec);
        if ptr.is_null() {
            return E_OUTOFMEMORY;
        }
        unsafe { *ppsz_icon = ptr };
        S_OK
    }

    unsafe extern "system" fn cmd_get_tool_tip(
        _this: *mut AnyVertoCommand,
        _items: *mut IShellItemArray,
        ppsz_tip: *mut LPWSTR,
    ) -> HRESULT {
        if ppsz_tip.is_null() {
            return E_POINTER;
        }
        let ptr = alloc_co_task_wide("Convert selected file(s) offline with AnyVerto");
        if ptr.is_null() {
            return E_OUTOFMEMORY;
        }
        unsafe { *ppsz_tip = ptr };
        S_OK
    }

    unsafe extern "system" fn cmd_get_canonical_name(
        _this: *mut AnyVertoCommand,
        pguid: *mut GUID,
    ) -> HRESULT {
        if pguid.is_null() {
            return E_POINTER;
        }
        unsafe { *pguid = CLSID_ANYVERTO_EXPLORER_COMMAND };
        S_OK
    }

    unsafe extern "system" fn cmd_get_state(
        _this: *mut AnyVertoCommand,
        items: *mut IShellItemArray,
        _ok_to_be_slow: BOOL,
        p_state: *mut u32,
    ) -> HRESULT {
        if p_state.is_null() {
            return E_POINTER;
        }
        if items.is_null() {
            unsafe { *p_state = ECS_ENABLED };
            return S_OK;
        }
        let mut count: DWORD = 0;
        let get_count = unsafe { (*(*items).lp_vtbl).get_count };
        if unsafe { get_count(items, &mut count) } >= 0 && count > 0 {
            unsafe { *p_state = ECS_ENABLED };
        } else {
            unsafe { *p_state = ECS_HIDDEN };
        }
        S_OK
    }

    unsafe extern "system" fn cmd_invoke(
        _this: *mut AnyVertoCommand,
        items: *mut IShellItemArray,
        _bind_ctx: *mut c_void,
    ) -> HRESULT {
        let Some(exe) = resolve_exe_beside_dll() else {
            return E_FAIL;
        };
        let paths = unsafe { collect_selected_paths(items) };
        if paths.is_empty() {
            return E_FAIL;
        }
        if spawn_anyverto_with_paths(&exe, &paths) {
            S_OK
        } else {
            E_FAIL
        }
    }

    unsafe extern "system" fn cmd_get_flags(
        _this: *mut AnyVertoCommand,
        p_flags: *mut u32,
    ) -> HRESULT {
        if p_flags.is_null() {
            return E_POINTER;
        }
        unsafe { *p_flags = ECF_DEFAULT };
        S_OK
    }

    unsafe extern "system" fn cmd_enum_sub_commands(
        _this: *mut AnyVertoCommand,
        pp_enum: *mut *mut c_void,
    ) -> HRESULT {
        if !pp_enum.is_null() {
            unsafe { *pp_enum = ptr::null_mut() };
        }
        E_NOTIMPL
    }

    // ── IClassFactory Implementation ──────────────────────────────────────────

    #[repr(C)]
    struct IClassFactoryVtbl {
        query_interface:
            unsafe extern "system" fn(*mut ClassFactory, *const GUID, *mut *mut c_void) -> HRESULT,
        add_ref: unsafe extern "system" fn(*mut ClassFactory) -> ULONG,
        release: unsafe extern "system" fn(*mut ClassFactory) -> ULONG,
        create_instance: unsafe extern "system" fn(
            *mut ClassFactory,
            *mut c_void,
            *const GUID,
            *mut *mut c_void,
        ) -> HRESULT,
        lock_server: unsafe extern "system" fn(*mut ClassFactory, BOOL) -> HRESULT,
    }

    #[repr(C)]
    struct ClassFactory {
        lp_vtbl: *const IClassFactoryVtbl,
        ref_count: AtomicU32,
    }

    static FACTORY_VTBL: IClassFactoryVtbl = IClassFactoryVtbl {
        query_interface: cf_query_interface,
        add_ref: cf_add_ref,
        release: cf_release,
        create_instance: cf_create_instance,
        lock_server: cf_lock_server,
    };

    unsafe extern "system" fn cf_query_interface(
        this: *mut ClassFactory,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        unsafe { *ppv = ptr::null_mut() };
        if riid.is_null() {
            return E_NOINTERFACE;
        }
        let iid = unsafe { *riid };
        if iid == IID_IUNKNOWN || iid == IID_ICLASS_FACTORY {
            unsafe {
                *ppv = this.cast();
                cf_add_ref(this);
            }
            return S_OK;
        }
        E_NOINTERFACE
    }

    unsafe extern "system" fn cf_add_ref(this: *mut ClassFactory) -> ULONG {
        unsafe { (*this).ref_count.fetch_add(1, Ordering::Relaxed) + 1 }
    }

    unsafe extern "system" fn cf_release(this: *mut ClassFactory) -> ULONG {
        let prev = unsafe { (*this).ref_count.fetch_sub(1, Ordering::Release) };
        if prev == 1 {
            core::sync::atomic::fence(Ordering::Acquire);
            unsafe {
                drop(Box::from_raw(this));
            }
            G_OBJ_COUNT.fetch_sub(1, Ordering::Release);
            return 0;
        }
        prev - 1
    }

    unsafe extern "system" fn cf_create_instance(
        _this: *mut ClassFactory,
        p_unk_outer: *mut c_void,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        unsafe { *ppv = ptr::null_mut() };
        if !p_unk_outer.is_null() {
            return CLASS_E_NOAGGREGATION;
        }
        let cmd = Box::into_raw(Box::new(AnyVertoCommand {
            lp_vtbl: &COMMAND_VTBL,
            ref_count: AtomicU32::new(1),
        }));
        G_OBJ_COUNT.fetch_add(1, Ordering::Relaxed);
        let hr = unsafe { cmd_query_interface(cmd, riid, ppv) };
        unsafe {
            cmd_release(cmd);
        }
        hr
    }

    unsafe extern "system" fn cf_lock_server(_this: *mut ClassFactory, f_lock: BOOL) -> HRESULT {
        if f_lock != 0 {
            G_LOCK_COUNT.fetch_add(1, Ordering::Relaxed);
        } else {
            G_LOCK_COUNT.fetch_sub(1, Ordering::Release);
        }
        S_OK
    }

    // ── DLL Exports ───────────────────────────────────────────────────────────

    #[unsafe(no_mangle)]
    pub extern "system" fn DllMain(
        hmodule: HMODULE,
        reason: DWORD,
        _reserved: *mut c_void,
    ) -> BOOL {
        if reason == DLL_PROCESS_ATTACH {
            store_hmodule(hmodule);
        }
        1
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn DllGetClassObject(
        rclsid: *const GUID,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        unsafe { *ppv = ptr::null_mut() };
        if rclsid.is_null() || unsafe { *rclsid } != CLSID_ANYVERTO_EXPLORER_COMMAND {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let factory = Box::into_raw(Box::new(ClassFactory {
            lp_vtbl: &FACTORY_VTBL,
            ref_count: AtomicU32::new(1),
        }));
        G_OBJ_COUNT.fetch_add(1, Ordering::Relaxed);
        let hr = unsafe { cf_query_interface(factory, riid, ppv) };
        unsafe {
            cf_release(factory);
        }
        hr
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn DllCanUnloadNow() -> HRESULT {
        if G_OBJ_COUNT.load(Ordering::Acquire) == 0 && G_LOCK_COUNT.load(Ordering::Acquire) == 0 {
            S_OK
        } else {
            S_FALSE
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::win::quote_win32_arg;

    #[test]
    fn quotes_spaces_unicode_and_trailing_backslashes_safely() {
        assert_eq!(
            quote_win32_arg(r"C:\My Folder\日本語 file.png"),
            r#""C:\My Folder\日本語 file.png""#
        );
        assert_eq!(
            quote_win32_arg(r"C:\Folder With Trailing\"),
            r#""C:\Folder With Trailing\\""#
        );
        assert_eq!(
            quote_win32_arg(r#"C:\Path\a "quoted" name.txt"#),
            r#""C:\Path\a \"quoted\" name.txt""#
        );
    }
}
