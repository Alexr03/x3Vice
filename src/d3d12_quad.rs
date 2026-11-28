//! Self-contained DirectX 12 fullscreen alpha-blended RGBA overlay pass.
//!
//! Draws a `DXGI_FORMAT_B8G8R8A8_UNORM` or `R8G8B8A8_UNORM` overlay texture over
//! any host swapchain backbuffer already in `D3D12_RESOURCE_STATE_RENDER_TARGET` state
//! using a single root descriptor table + 3-vertex fullscreen triangle (`DrawInstanced(3, 1, 0, 0)`).

#[cfg(windows)]
use std::sync::Mutex;

#[cfg(windows)]
use windows::Win32::Graphics::Direct3D::{
    D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, ID3DBlob,
};
#[cfg(windows)]
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
#[cfg(windows)]
use windows::Win32::Graphics::Direct3D12::*;
#[cfg(windows)]
use windows::Win32::Graphics::Dxgi::Common::*;
#[cfg(windows)]
use windows::core::{PCSTR, s};

#[cfg(windows)]
const SHADER_SRC: &str = r#"
Texture2D<float4> gOverlay : register(t0);
SamplerState gSamp : register(s0);

struct VSOut {
    float4 pos : SV_Position;
    float2 uv  : TEXCOORD0;
};

VSOut VSMain(uint id : SV_VertexID) {
    VSOut o;
    float2 p = float2((id == 1) ? 3.0 : -1.0, (id == 2) ? -3.0 : 1.0);
    o.pos = float4(p, 0.0, 1.0);
    o.uv  = float2((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return o;
}

float4 PSMain(VSOut i) : SV_Target {
    return gOverlay.Sample(gSamp, i.uv);
}
"#;

#[cfg(windows)]
struct QuadPipeline {
    root_sig: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    rtv_format: DXGI_FORMAT,
    srv_heap: ID3D12DescriptorHeap,
    rtv_heap: ID3D12DescriptorHeap,
    device_ptr: usize,
}

#[cfg(windows)]
unsafe impl Send for QuadPipeline {}

#[cfg(windows)]
static PIPELINE: Mutex<Option<QuadPipeline>> = Mutex::new(None);

#[cfg(windows)]
fn compile_hlsl(entry: PCSTR, target: PCSTR) -> Option<ID3DBlob> {
    let mut blob: Option<ID3DBlob> = None;
    let mut err: Option<ID3DBlob> = None;
    unsafe {
        if D3DCompile(
            SHADER_SRC.as_ptr().cast(),
            SHADER_SRC.len(),
            None,
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut blob,
            Some(&mut err),
        )
        .is_ok()
        {
            blob
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn create_pipeline(device: &ID3D12Device, format: DXGI_FORMAT) -> Option<QuadPipeline> {
    let vs = compile_hlsl(s!("VSMain"), s!("vs_5_0"))?;
    let ps = compile_hlsl(s!("PSMain"), s!("ps_5_0"))?;

    let range = D3D12_DESCRIPTOR_RANGE {
        RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
        NumDescriptors: 1,
        BaseShaderRegister: 0,
        RegisterSpace: 0,
        OffsetInDescriptorsFromTableStart: 0,
    };
    let param = D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                NumDescriptorRanges: 1,
                pDescriptorRanges: &range,
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
    };
    let sampler = D3D12_STATIC_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
        MaxLOD: f32::MAX,
        ..Default::default()
    };
    let rs_desc = D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: 1,
        pParameters: &param,
        NumStaticSamplers: 1,
        pStaticSamplers: &sampler,
        Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
    };

    unsafe {
        let mut rs_blob: Option<ID3DBlob> = None;
        D3D12SerializeRootSignature(
            &rs_desc,
            D3D_ROOT_SIGNATURE_VERSION_1,
            &mut rs_blob,
            None,
        )
        .ok()?;
        let rs_blob = rs_blob?;
        let rs_slice = std::slice::from_raw_parts(
            rs_blob.GetBufferPointer().cast::<u8>(),
            rs_blob.GetBufferSize(),
        );
        let root_sig: ID3D12RootSignature = device.CreateRootSignature(0, rs_slice).ok()?;

        let mut pso_desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::ManuallyDrop::new(Some(root_sig.clone())),
            VS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: vs.GetBufferPointer(),
                BytecodeLength: vs.GetBufferSize(),
            },
            PS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: ps.GetBufferPointer(),
                BytecodeLength: ps.GetBufferSize(),
            },
            SampleMask: u32::MAX,
            RasterizerState: D3D12_RASTERIZER_DESC {
                FillMode: D3D12_FILL_MODE_SOLID,
                CullMode: D3D12_CULL_MODE_NONE,
                ..Default::default()
            },
            PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
            NumRenderTargets: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        pso_desc.RTVFormats[0] = format;
        pso_desc.BlendState.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D12_BLEND_SRC_ALPHA,
            DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D12_BLEND_OP_ADD,
            SrcBlendAlpha: D3D12_BLEND_ONE,
            DestBlendAlpha: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D12_BLEND_OP_ADD,
            RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8,
            ..Default::default()
        };
        let pso_res: windows::core::Result<ID3D12PipelineState> =
            device.CreateGraphicsPipelineState(&pso_desc);
        std::mem::ManuallyDrop::drop(&mut pso_desc.pRootSignature);
        let pso = pso_res.ok()?;

        let srv_heap: ID3D12DescriptorHeap = device
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 1,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                ..Default::default()
            })
            .ok()?;
        let rtv_heap: ID3D12DescriptorHeap = device
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                NumDescriptors: 1,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
                ..Default::default()
            })
            .ok()?;

        Some(QuadPipeline {
            root_sig,
            pso,
            rtv_format: format,
            srv_heap,
            rtv_heap,
            device_ptr: windows::core::Interface::as_raw(device) as usize,
        })
    }
}

/// Alpha-blends `texture` fullscreen onto `back` (`D3D12_RESOURCE_STATE_RENDER_TARGET`).
#[cfg(windows)]
pub fn record_fullscreen_quad(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    texture: &ID3D12Resource,
    tex_format: DXGI_FORMAT,
) -> bool {
    let dev_ptr = windows::core::Interface::as_raw(device) as usize;
    let back_desc = unsafe { back.GetDesc() };
    let mut guard = PIPELINE.lock().unwrap_or_else(|e| e.into_inner());
    let need_rebuild = guard
        .as_ref()
        .is_none_or(|p| p.device_ptr != dev_ptr || p.rtv_format != back_desc.Format);
    if need_rebuild {
        *guard = create_pipeline(device, back_desc.Format);
    }
    let Some(pipe) = guard.as_ref() else {
        return false;
    };

    unsafe {
        let srv_desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: tex_format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV {
                    MipLevels: 1,
                    ..Default::default()
                },
            },
        };
        device.CreateShaderResourceView(
            texture,
            Some(&srv_desc),
            pipe.srv_heap.GetCPUDescriptorHandleForHeapStart(),
        );
        let rtv_cpu = pipe.rtv_heap.GetCPUDescriptorHandleForHeapStart();
        device.CreateRenderTargetView(back, None, rtv_cpu);

        let vp = D3D12_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: back_desc.Width as f32,
            Height: back_desc.Height as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        let sc = windows::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: back_desc.Width as i32,
            bottom: back_desc.Height as i32,
        };
        list.OMSetRenderTargets(1, Some(&rtv_cpu), false, None);
        list.RSSetViewports(&[vp]);
        list.RSSetScissorRects(&[sc]);
        list.SetGraphicsRootSignature(&pipe.root_sig);
        list.SetPipelineState(&pipe.pso);
        let heaps = [Some(pipe.srv_heap.clone())];
        list.SetDescriptorHeaps(&heaps);
        list.SetGraphicsRootDescriptorTable(0, pipe.srv_heap.GetGPUDescriptorHandleForHeapStart());
        list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        list.DrawInstanced(3, 1, 0, 0);
    }
    true
}
