/*
MIT License

Copyright (c) 2026 usagi / USAGI.NETWORK

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/
// Optional VRChat Avatars SDK 3 adapter. Compiles cleanly as an empty file
// in plain Unity projects where VRC_SDK_VRCSDK3 is not defined.
// While sitting, the clip moves the whole body and the head, and tracking resumes on standing up.
#if UNITY_EDITOR && VRC_SDK_VRCSDK3
using System.Collections.Generic;
using System.IO;
using UnityEditor;
using UnityEditor.Animations;
using UnityEngine;
using VRC.Core;
using VRC.Dynamics;
using VRC.SDK3.Avatars.Components;
using VRC.SDK3.Avatars.ScriptableObjects;
using VRC.SDK3.Dynamics.PhysBone.Components;
using VRC.SDKBase;

namespace UsagiNetwork.Lagomorphs
{
    public static class VRChatBuilder
    {
        const float MinBoneLength = 0.005f;
        const float MinShoulderHeight = 0.20f;
        const float MinColliderRadius = 0.015f;
        const string SitParam = "UAM_Sit";
        const string SniffParam = "UAM_Sniff";
        const string EyesClosedParam = "UAM_EyesClosed";

        struct EarSpec
        {
            public float Radius;
            public float Pull;
            public float Spring;
            public float Stiffness;
            public float Gravity;
            public float Immobile;
            public float MaxAngleX;
        }

        static float SegDist(Vector3 p, Vector3 a, Vector3 b)
        {
            var ab = b - a;
            float len2 = ab.sqrMagnitude;
            float t = len2 < 1e-12f ? 0f : Mathf.Clamp01(Vector3.Dot(p - a, ab) / len2);
            return Vector3.Distance(p, a + ab * t);
        }

        static string Beside(string path, string name)
        {
            return Path.GetDirectoryName(path).Replace('\\', '/') + "/" + name;
        }

        static Transform FindByName(Transform root, string name)
        {
            foreach (var t in root.GetComponentsInChildren<Transform>(true))
                if (t.name == name) return t;
            return null;
        }

        static int BoneIndex(Transform[] sourceBones, string name)
        {
            for (int i = 0; i < sourceBones.Length; i++)
                if (sourceBones[i] != null && sourceBones[i].name == name) return i;
            return -1;
        }

        static Vector3 ComputeViewPosition(GameObject root, Animator animator, SkinnedMeshRenderer skin)
        {
            var head = animator.GetBoneTransform(HumanBodyBones.Head);
            if (head == null) return new Vector3(0f, 0.6f, 0.06f);
            Vector3 headLocal = root.transform.InverseTransformPoint(head.position);
            float scaleRatio = Mathf.Max(0.2f, headLocal.y / 0.588f);

            // Attempt to measure eye plane from submesh 1 (Parts) vertices above the head bone.
            var mesh = skin != null ? skin.sharedMesh : null;
            if (mesh != null && mesh.subMeshCount > 1)
            {
                var verts = mesh.vertices;
                var tris = mesh.GetTriangles(1);
                var used = new HashSet<int>(tris);
                float sumY = 0f, sumZ = 0f;
                int count = 0;
                foreach (int idx in used)
                {
                    var p = root.transform.InverseTransformPoint(skin.transform.TransformPoint(verts[idx]));
                    // Eyes sit slightly above the head bone pivot, symmetric across X, forward of head pivot.
                    if (Mathf.Abs(p.x) > 0.01f * scaleRatio &&
                        p.y >= headLocal.y - 0.01f * scaleRatio &&
                        p.y <= headLocal.y + 0.09f * scaleRatio &&
                        p.z >= headLocal.z + 0.01f * scaleRatio &&
                        p.z <= headLocal.z + 0.14f * scaleRatio)
                    {
                        sumY += p.y;
                        sumZ += p.z;
                        count++;
                    }
                }
                if (count >= 12)
                {
                    return new Vector3(0f, sumY / count, sumZ / count);
                }
            }
            return new Vector3(0f, headLocal.y + 0.025f * scaleRatio, headLocal.z + 0.055f * scaleRatio);
        }

        static VRCAvatarDescriptor.CustomAnimLayer MakeLayer(VRCAvatarDescriptor.AnimLayerType type, bool isDefault, RuntimeAnimatorController controller = null)
        {
            return new VRCAvatarDescriptor.CustomAnimLayer
            {
                type = type,
                isDefault = isDefault,
                isEnabled = false,
                animatorController = controller,
                mask = null,
            };
        }

        static AnimationClip BuildAutoBlinkClip(string path, SkinnedMeshRenderer skin, Transform rootTf)
        {
            string assetPath = Beside(path, "VRChat AutoBlink.anim");
            var clip = new AnimationClip { name = "VRChat AutoBlink" };
            var curve = new AnimationCurve(
                new Keyframe(0.00f, 0f),
                new Keyframe(3.80f, 0f),
                new Keyframe(3.88f, 100f),
                new Keyframe(3.96f, 0f),
                new Keyframe(4.20f, 0f)
            );
            string skinPath = AnimationUtility.CalculateTransformPath(skin.transform, rootTf);
            clip.SetCurve(skinPath, typeof(SkinnedMeshRenderer), "blendShape.blink", curve);
            var settings = AnimationUtility.GetAnimationClipSettings(clip);
            settings.loopTime = true;
            AnimationUtility.SetAnimationClipSettings(clip, settings);
            return RigImporter.Save(clip, assetPath);
        }

        static AnimationClip BuildEyesClosedClip(string path, SkinnedMeshRenderer skin, Transform rootTf)
        {
            string assetPath = Beside(path, "VRChat EyesClosed.anim");
            var clip = new AnimationClip { name = "VRChat EyesClosed" };
            string skinPath = AnimationUtility.CalculateTransformPath(skin.transform, rootTf);
            clip.SetCurve(skinPath, typeof(SkinnedMeshRenderer), "blendShape.blink", AnimationCurve.Constant(0f, 1f / 60f, 100f));
            return RigImporter.Save(clip, assetPath);
        }

        static AnimationClip BuildFaceIdleClip(string path, SkinnedMeshRenderer skin, Transform rootTf)
        {
            string assetPath = Beside(path, "VRChat Face Idle.anim");
            var clip = new AnimationClip { name = "VRChat Face Idle" };
            string skinPath = AnimationUtility.CalculateTransformPath(skin.transform, rootTf);
            // Key only nostril so VRChat JawFlapBlendShape voice lip-sync on lip stays untouched.
            clip.SetCurve(skinPath, typeof(SkinnedMeshRenderer), "blendShape.nostril", AnimationCurve.Constant(0f, 1f / 60f, 0f));
            return RigImporter.Save(clip, assetPath);
        }

        static AnimationClip BuildSniffClip(string path, SkinnedMeshRenderer skin, Transform rootTf)
        {
            string assetPath = Beside(path, "VRChat Sniff.anim");
            var clip = new AnimationClip { name = "VRChat Sniff" };
            var curve = new AnimationCurve(
                new Keyframe(0.00f, 0f),
                new Keyframe(0.09f, 85f),
                new Keyframe(0.20f, 15f),
                new Keyframe(0.32f, 70f),
                new Keyframe(0.45f, 0f)
            );
            string skinPath = AnimationUtility.CalculateTransformPath(skin.transform, rootTf);
            clip.SetCurve(skinPath, typeof(SkinnedMeshRenderer), "blendShape.nostril", curve);
            var settings = AnimationUtility.GetAnimationClipSettings(clip);
            settings.loopTime = true;
            AnimationUtility.SetAnimationClipSettings(clip, settings);
            return RigImporter.Save(clip, assetPath);
        }

        static AnimatorController BuildFxController(string path, AnimationClip blinkClip, AnimationClip eyesClosedClip, AnimationClip faceIdleClip, AnimationClip sniffClip)
        {
            string assetPath = Beside(path, "VRChat FX.controller");
            var existing = AssetDatabase.LoadAssetAtPath<AnimatorController>(assetPath);
            if (existing != null) AssetDatabase.DeleteAsset(assetPath);
            var controller = AnimatorController.CreateAnimatorControllerAtPath(assetPath);
            controller.AddParameter(EyesClosedParam, AnimatorControllerParameterType.Bool);
            controller.AddParameter(SniffParam, AnimatorControllerParameterType.Bool);

            var blinkSm = controller.layers[0].stateMachine;
            var autoBlink = blinkSm.AddState("AutoBlink", new Vector3(260, 0, 0));
            autoBlink.motion = blinkClip;
            autoBlink.writeDefaultValues = false;
            blinkSm.defaultState = autoBlink;

            var eyesClosed = blinkSm.AddState("EyesClosed", new Vector3(260, 80, 0));
            eyesClosed.motion = eyesClosedClip;
            eyesClosed.writeDefaultValues = false;

            var tb1 = autoBlink.AddTransition(eyesClosed);
            tb1.hasExitTime = false;
            tb1.duration = 0.08f;
            tb1.AddCondition(AnimatorConditionMode.If, 0f, EyesClosedParam);

            var tb2 = eyesClosed.AddTransition(autoBlink);
            tb2.hasExitTime = false;
            tb2.duration = 0.08f;
            tb2.AddCondition(AnimatorConditionMode.IfNot, 0f, EyesClosedParam);

            if (faceIdleClip != null && sniffClip != null)
            {
                controller.AddLayer("Face");
                var layers = controller.layers;
                layers[1].defaultWeight = 1f;
                controller.layers = layers;

                var faceSm = controller.layers[1].stateMachine;
                var faceIdle = faceSm.AddState("Idle", new Vector3(260, 0, 0));
                faceIdle.motion = faceIdleClip;
                faceIdle.writeDefaultValues = false;
                faceSm.defaultState = faceIdle;

                var sniff = faceSm.AddState("Sniff", new Vector3(260, 80, 0));
                sniff.motion = sniffClip;
                sniff.writeDefaultValues = false;

                var ts1 = faceIdle.AddTransition(sniff);
                ts1.hasExitTime = false;
                ts1.duration = 0.06f;
                ts1.AddCondition(AnimatorConditionMode.If, 0f, SniffParam);

                var ts2 = sniff.AddTransition(faceIdle);
                ts2.hasExitTime = false;
                ts2.duration = 0.06f;
                ts2.AddCondition(AnimatorConditionMode.IfNot, 0f, SniffParam);
            }
            return controller;
        }

        static void SetTracking(VRCAnimatorTrackingControl tc, VRC_AnimatorTrackingControl.TrackingType allType, bool sitPose)
        {
            tc.trackingLeftFingers = allType;
            tc.trackingRightFingers = allType;
            tc.trackingEyes = allType;
            tc.trackingMouth = allType;
            var limb = sitPose ? VRC_AnimatorTrackingControl.TrackingType.Animation : allType;
            // A tracked head stays at standing height and would hold the body up.
            tc.trackingHead = limb;
            tc.trackingHip = limb;
            tc.trackingLeftFoot = limb;
            tc.trackingRightFoot = limb;
            tc.trackingLeftHand = limb;
            tc.trackingRightHand = limb;
        }

        static AnimationClip BuildActionIdleClip(string path)
        {
            string assetPath = Beside(path, "VRChat Action Idle.anim");
            var clip = new AnimationClip { name = "VRChat Action Idle" };
            // One inert curve avoids VRChat SDK's Write Defaults OFF + empty clip warning.
            clip.SetCurve("_UAM_ActionIdle", typeof(GameObject), "m_IsActive", AnimationCurve.Constant(0f, 1f / 60f, 0f));
            return RigImporter.Save(clip, assetPath);
        }

        static AnimatorController BuildActionController(string path, AnimationClip[] sitClips)
        {
            string assetPath = Beside(path, "VRChat Action.controller");
            var existing = AssetDatabase.LoadAssetAtPath<AnimatorController>(assetPath);
            if (existing != null) AssetDatabase.DeleteAsset(assetPath);
            var controller = AnimatorController.CreateAnimatorControllerAtPath(assetPath);
            controller.AddParameter(SitParam, AnimatorControllerParameterType.Bool);
            var sm = controller.layers[0].stateMachine;

            var idle = sm.AddState("Idle", new Vector3(260, 0, 0));
            idle.motion = BuildActionIdleClip(path);
            idle.writeDefaultValues = false;
            var idleBlend = idle.AddStateMachineBehaviour<VRCPlayableLayerControl>();
            idleBlend.layer = VRC_PlayableLayerControl.BlendableLayer.Action;
            idleBlend.goalWeight = 0f;
            idleBlend.blendDuration = 0.2f;
            var idleTrack = idle.AddStateMachineBehaviour<VRCAnimatorTrackingControl>();
            SetTracking(idleTrack, VRC_AnimatorTrackingControl.TrackingType.Tracking, false);
            sm.defaultState = idle;

            var sitDown = sm.AddState("Sit Down", new Vector3(260, 80, 0));
            sitDown.motion = sitClips[1];
            sitDown.iKOnFeet = false;
            sitDown.writeDefaultValues = false;
            var downBlend = sitDown.AddStateMachineBehaviour<VRCPlayableLayerControl>();
            downBlend.layer = VRC_PlayableLayerControl.BlendableLayer.Action;
            downBlend.goalWeight = 1f;
            downBlend.blendDuration = 0.2f;
            var downTrack = sitDown.AddStateMachineBehaviour<VRCAnimatorTrackingControl>();
            SetTracking(downTrack, VRC_AnimatorTrackingControl.TrackingType.Tracking, true);

            var sitting = sm.AddState("Sitting", new Vector3(260, 160, 0));
            sitting.motion = sitClips[0];
            sitting.iKOnFeet = false;
            sitting.writeDefaultValues = false;

            var standUp = sm.AddState("Stand Up", new Vector3(260, 240, 0));
            standUp.motion = sitClips[2];
            standUp.iKOnFeet = false;
            standUp.writeDefaultValues = false;

            var t1 = idle.AddTransition(sitDown);
            t1.hasExitTime = false;
            t1.duration = 0f;
            t1.AddCondition(AnimatorConditionMode.If, 0f, SitParam);

            var t2 = sitDown.AddTransition(sitting);
            t2.hasExitTime = true;
            t2.exitTime = 1f;
            t2.duration = 0f;

            var t3 = sitting.AddTransition(standUp);
            t3.hasExitTime = false;
            t3.duration = 0f;
            t3.AddCondition(AnimatorConditionMode.IfNot, 0f, SitParam);

            var t4 = standUp.AddTransition(idle);
            t4.hasExitTime = true;
            t4.exitTime = 1f;
            t4.duration = 0f;

            return controller;
        }

        static VRCExpressionParameters BuildParameters(string path)
        {
            string assetPath = Beside(path, "VRChat Parameters.asset");
            var paramsAsset = ScriptableObject.CreateInstance<VRCExpressionParameters>();
            paramsAsset.parameters = new[]
            {
                new VRCExpressionParameters.Parameter
                {
                    name = SitParam,
                    valueType = VRCExpressionParameters.ValueType.Bool,
                    defaultValue = 0f,
                    saved = false,
                    networkSynced = true,
                },
                new VRCExpressionParameters.Parameter
                {
                    name = SniffParam,
                    valueType = VRCExpressionParameters.ValueType.Bool,
                    defaultValue = 0f,
                    saved = false,
                    networkSynced = true,
                },
                new VRCExpressionParameters.Parameter
                {
                    name = EyesClosedParam,
                    valueType = VRCExpressionParameters.ValueType.Bool,
                    defaultValue = 0f,
                    saved = false,
                    networkSynced = true,
                },
            };
            return RigImporter.Save(paramsAsset, assetPath);
        }

        static VRCExpressionsMenu BuildMenu(string path)
        {
            string assetPath = Beside(path, "VRChat Menu.asset");
            var menu = ScriptableObject.CreateInstance<VRCExpressionsMenu>();
            menu.controls = new List<VRCExpressionsMenu.Control>
            {
                new VRCExpressionsMenu.Control
                {
                    name = "Sit",
                    type = VRCExpressionsMenu.Control.ControlType.Toggle,
                    parameter = new VRCExpressionsMenu.Control.Parameter { name = SitParam },
                    value = 1f,
                },
                new VRCExpressionsMenu.Control
                {
                    name = "Sniff",
                    type = VRCExpressionsMenu.Control.ControlType.Toggle,
                    parameter = new VRCExpressionsMenu.Control.Parameter { name = SniffParam },
                    value = 1f,
                },
                new VRCExpressionsMenu.Control
                {
                    name = "Close Eyes",
                    type = VRCExpressionsMenu.Control.ControlType.Toggle,
                    parameter = new VRCExpressionsMenu.Control.Parameter { name = EyesClosedParam },
                    value = 1f,
                },
            };
            return RigImporter.Save(menu, assetPath);
        }

        static EarSpec ClassifyEarSpec(int rootIdx, int flexIdx, Transform[] sourceBones, Vector3[] tips)
        {
            if (flexIdx >= 0)
            {
                // Semi-lop (two-segment chain with EarFlex).
                return new EarSpec { Radius = 0.022f, Pull = 0.22f, Spring = 0.25f, Stiffness = 0.25f, Gravity = 0.12f, Immobile = 0.20f, MaxAngleX = 45f };
            }
            if (tips[rootIdx].y < sourceBones[rootIdx].position.y)
            {
                // Lop (single downward-hanging ear bone).
                return new EarSpec { Radius = 0.025f, Pull = 0.20f, Spring = 0.22f, Stiffness = 0.28f, Gravity = 0.14f, Immobile = 0.20f, MaxAngleX = 40f };
            }
            // Upright ear.
            return new EarSpec { Radius = 0.025f, Pull = 0.30f, Spring = 0.20f, Stiffness = 0.45f, Gravity = 0.04f, Immobile = 0.25f, MaxAngleX = 35f };
        }

        static void ConfigureEarPhysBones(Transform copyRoot, Animator animator, Vector3 viewPosition, Transform[] sourceBones, Vector3[] tips)
        {
            var earSpecs = new List<(Transform rootTf, Transform termTf, int rootIdx, EarSpec spec)>();
            var segments = new List<(Vector3 a, Vector3 b)>();
            float maxEarRadius = 0f;

            foreach (var side in new[] { "L", "R" })
            {
                string boneName = "Ear." + side;
                string flexName = "EarFlex." + side;
                int rootIdx = BoneIndex(sourceBones, boneName);
                if (rootIdx < 0 || rootIdx >= tips.Length) continue;
                var rootTf = FindByName(copyRoot, boneName);
                if (rootTf == null) continue;

                int flexIdx = BoneIndex(sourceBones, flexName);
                int termIdx = flexIdx >= 0 ? flexIdx : rootIdx;
                var termTf = termIdx == rootIdx ? rootTf : FindByName(copyRoot, flexName);
                if (termTf == null) { termTf = rootTf; termIdx = rootIdx; flexIdx = -1; }

                float totalLen = Vector3.Distance(tips[termIdx], sourceBones[rootIdx].position);
                if (totalLen <= MinBoneLength) continue;

                var spec = ClassifyEarSpec(rootIdx, flexIdx, sourceBones, tips);
                earSpecs.Add((rootTf, termTf, rootIdx, spec));
                maxEarRadius = Mathf.Max(maxEarRadius, spec.Radius);
                segments.Add((sourceBones[rootIdx].position, tips[rootIdx]));
                if (flexIdx >= 0)
                    segments.Add((sourceBones[flexIdx].position, tips[flexIdx]));
            }

            // Add a Head sphere collider only when it clears all ear segments at rest.
            VRCPhysBoneCollider headCollider = null;
            if (segments.Count > 0)
            {
                var headTf = (animator != null ? animator.GetBoneTransform(HumanBodyBones.Head) : null)
                             ?? FindByName(copyRoot, "Head");
                if (headTf != null)
                {
                    Vector3 gazeLocal = headTf.InverseTransformPoint(copyRoot.TransformPoint(viewPosition));
                    Vector3 centerLocal = new Vector3(0f, gazeLocal.y * 0.5f, gazeLocal.z * 0.35f);
                    Vector3 centerWorld = headTf.TransformPoint(centerLocal);
                    float minDist = float.PositiveInfinity;
                    foreach (var (a, b) in segments)
                        minDist = Mathf.Min(minDist, SegDist(centerWorld, a, b));
                    float r = minDist - maxEarRadius - 0.005f;
                    if (!float.IsNaN(r) && !float.IsInfinity(r) && r >= MinColliderRadius)
                    {
                        headCollider = headTf.gameObject.AddComponent<VRCPhysBoneCollider>();
                        headCollider.rootTransform = headTf;
                        headCollider.shapeType = VRCPhysBoneColliderBase.ShapeType.Sphere;
                        headCollider.position = centerLocal;
                        headCollider.radius = r;
                    }
                }
            }

            foreach (var (rootTf, termTf, rootIdx, spec) in earSpecs)
            {
                var pb = rootTf.gameObject.AddComponent<VRCPhysBone>();
                pb.rootTransform = rootTf;
                pb.pull = spec.Pull;
                pb.spring = spec.Spring;
                pb.stiffness = spec.Stiffness;
                pb.gravity = spec.Gravity;
                pb.immobile = spec.Immobile;
                pb.radius = spec.Radius;
                pb.limitType = VRCPhysBoneBase.LimitType.Angle;
                pb.maxAngleX = spec.MaxAngleX;
                if (headCollider != null)
                    pb.colliders = new List<VRCPhysBoneColliderBase> { headCollider };
                pb.endpointPosition = termTf == rootTf
                    ? rootTf.InverseTransformPoint(tips[rootIdx])
                    : Vector3.zero;
            }
        }

        static void AddTailPhysBone(Transform copyRoot, Transform[] sourceBones, Vector3[] tips)
        {
            int rootIdx = BoneIndex(sourceBones, "Tail");
            if (rootIdx < 0 || rootIdx >= tips.Length) return;
            var rootTf = FindByName(copyRoot, "Tail");
            if (rootTf == null) return;

            float totalLen = Vector3.Distance(tips[rootIdx], sourceBones[rootIdx].position);
            if (totalLen <= MinBoneLength) return;

            var pb = rootTf.gameObject.AddComponent<VRCPhysBone>();
            pb.rootTransform = rootTf;
            pb.pull = 0.28f;
            pb.spring = 0.22f;
            pb.stiffness = 0.40f;
            pb.gravity = 0.06f;
            pb.immobile = 0.25f;
            pb.radius = 0.025f;
            pb.limitType = VRCPhysBoneBase.LimitType.Angle;
            pb.maxAngleX = 45f;
            pb.endpointPosition = rootTf.InverseTransformPoint(tips[rootIdx]);
        }

        public static void Build(string path, string name, GameObject sourceRoot, SkinnedMeshRenderer sourceSkin, Transform[] sourceBones, Vector3[] tips, AnimationClip[] sitClips)
        {
            var copy = Object.Instantiate(sourceRoot);
            copy.name = name + " VRChat";
            try
            {
                var animator = copy.GetComponent<Animator>();
                var skin = copy.GetComponentInChildren<SkinnedMeshRenderer>();
                if (animator == null || skin == null)
                {
                    Debug.LogWarning("[Usagi Avatar Maker] VRChat prefab skipped (missing Animator or SkinnedMeshRenderer): " + path);
                    return;
                }
                animator.runtimeAnimatorController = null;

                var shoulder = animator.GetBoneTransform(HumanBodyBones.LeftUpperArm)
                            ?? animator.GetBoneTransform(HumanBodyBones.RightUpperArm);
                if (shoulder != null)
                {
                    float shoulderHeight = copy.transform.InverseTransformPoint(shoulder.position).y;
                    if (shoulderHeight < MinShoulderHeight)
                    {
                        Debug.LogWarning($"[Usagi Avatar Maker] {name} shoulder height is {shoulderHeight:F3} m (< {MinShoulderHeight:F2} m VRChat minimum). Scale the VRChat.prefab root up before uploading.");
                    }
                }

                var desc = copy.AddComponent<VRCAvatarDescriptor>();
                if (copy.GetComponent<PipelineManager>() == null)
                    copy.AddComponent<PipelineManager>();
                desc.ViewPosition = ComputeViewPosition(copy, animator, skin);

                if (skin.sharedMesh != null && skin.sharedMesh.GetBlendShapeIndex("lip") >= 0)
                {
                    desc.lipSync = VRC_AvatarDescriptor.LipSyncStyle.JawFlapBlendShape;
                    desc.VisemeSkinnedMesh = skin;
                    desc.MouthOpenBlendShapeName = "lip";
                }

                desc.customizeAnimationLayers = true;
                var baseLayers = new List<VRCAvatarDescriptor.CustomAnimLayer>
                {
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.Base, true),
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.Additive, true),
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.Gesture, true),
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.Action, true),
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.FX, true),
                };
                if (skin.sharedMesh != null && skin.sharedMesh.GetBlendShapeIndex("blink") >= 0)
                {
                    var blinkClip = BuildAutoBlinkClip(path, skin, copy.transform);
                    var eyesClosedClip = BuildEyesClosedClip(path, skin, copy.transform);
                    AnimationClip faceIdleClip = null;
                    AnimationClip sniffClip = null;
                    if (skin.sharedMesh.GetBlendShapeIndex("nostril") >= 0)
                    {
                        faceIdleClip = BuildFaceIdleClip(path, skin, copy.transform);
                        sniffClip = BuildSniffClip(path, skin, copy.transform);
                    }
                    var fxCtrl = BuildFxController(path, blinkClip, eyesClosedClip, faceIdleClip, sniffClip);
                    baseLayers[4] = MakeLayer(VRCAvatarDescriptor.AnimLayerType.FX, false, fxCtrl);
                }
                if (sitClips != null && sitClips.Length >= 3)
                {
                    if (sitClips[0] != null && sitClips[1] != null && sitClips[2] != null)
                    {
                        var actionCtrl = BuildActionController(path, sitClips);
                        baseLayers[3] = MakeLayer(VRCAvatarDescriptor.AnimLayerType.Action, false, actionCtrl);
                    }
                    else
                    {
                        Debug.LogWarning("[Usagi Avatar Maker] VRChat Action layer skipped (missing sit clip element): " + path);
                    }
                }
                desc.baseAnimationLayers = baseLayers.ToArray();
                desc.specialAnimationLayers = new[]
                {
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.Sitting, true),
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.TPose, true),
                    MakeLayer(VRCAvatarDescriptor.AnimLayerType.IKPose, true),
                };

                desc.customExpressions = true;
                desc.expressionParameters = BuildParameters(path);
                desc.expressionsMenu = BuildMenu(path);

                ConfigureEarPhysBones(copy.transform, animator, desc.ViewPosition, sourceBones, tips);
                AddTailPhysBone(copy.transform, sourceBones, tips);

                var prefabPath = Beside(path, "VRChat.prefab");
                var saved = PrefabUtility.SaveAsPrefabAsset(copy, prefabPath);
                if (saved == null) Debug.LogError("[Usagi Avatar Maker] Failed to save VRChat prefab at " + prefabPath);
                else Debug.Log("[Usagi Avatar Maker] Built VRChat prefab at " + prefabPath);
            }
            finally
            {
                Object.DestroyImmediate(copy);
            }
        }
    }
}
#endif
