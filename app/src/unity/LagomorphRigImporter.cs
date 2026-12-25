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
// The Humanoid controller plays the fitted sit clips without a second foot IK pass.
// A per-rig marker enables the optional long coat after contact clips are available.
// Version 6 scales lilToon strand spacing, cutout depth and tip variation with wool.
// Fit floor contact to the exported coat during stretch and normal-only
// shapes to the raised forearms of the wash clip at import time.
// Builds a rabbit made with Usagi Avatar Maker into Unity assets.
// A package carries the rabbit as data (Rabbit.usagirig.bytes and textures);
// this script turns that into a mesh, materials and a prefab next to it.
// A Humanoid rabbit also gets a clip of its own sitting pose, on four feet.
// Version 5 also builds a separate studio prefab with the fitted supports.
// Version 4 adds 60 Hz Generic clips. A Humanoid package also builds
// a separate RabbitRig with the seated mesh and its own skin weights.
#if UNITY_EDITOR
using System.Collections.Generic;
using System.IO;
using System.Linq;
using UnityEditor;
using UnityEditor.Animations;
using UnityEngine;
using UnityEngine.Rendering;

namespace UsagiNetwork.Lagomorphs
{
    [InitializeOnLoad]
    public class RigImporter : AssetPostprocessor
    {
        public const int Version = 6;
        const string Suffix = ".usagirig.bytes";
        const string FurShader = "Hidden/lilToonFurTwoPass";
        // Fur strands per metre of skin: lilToon's own fur preset tiles its noise 256 times over an atlas of about a metre.
        const float NoisePerMetre = 256f;
        const string PlainShader = "lilToon";

        // After this script is first compiled, the data imported with it is already there.
        static RigImporter() { EditorApplication.delayCall += BuildMissing; }

        static void OnPostprocessAllAssets(string[] imported, string[] deleted, string[] moved, string[] movedFrom)
        {
            if (imported.Any(p => p.EndsWith(Suffix) || p.EndsWith("/UAMFleece.txt") || p.EndsWith("/UAMSeat.txt") || p.EndsWith("/FurLay.png"))) EditorApplication.delayCall += BuildMissing;
        }

        /// Build every rabbit whose prefab is missing or older than its data.
        public static void BuildMissing()
        {
            foreach (var guid in AssetDatabase.FindAssets("t:TextAsset"))
            {
                var path = AssetDatabase.GUIDToAssetPath(guid);
                if (!path.EndsWith(Suffix)) continue;
                try
                {
                    var mesh = AssetDatabase.LoadAssetAtPath<Mesh>(Beside(path, "Rabbit Mesh.asset"));
                    var prefab = AssetDatabase.LoadAssetAtPath<GameObject>(Beside(path, "Rabbit.prefab"));
                    if (mesh == null || prefab == null || mesh.name != Stamp(path, File.ReadAllBytes(path))) Build(path);
                    // Importing the same rabbit again leaves it built but resets its textures. The lay of
                    // the fur is then no longer a normal map; sizes chosen by the user are left alone.
                    // A coat that stops at its edges, as earlier versions set it, leaves most of the body without strands.
                    else if (AssetImporter.GetAtPath(Beside(path, "FurLay.png")) is TextureImporter lay && lay.textureType != TextureImporterType.NormalMap ||
                        AssetImporter.GetAtPath(Beside(path, "Coat.png")) is TextureImporter coat && coat.wrapMode != TextureWrapMode.Repeat) Textures(path);
                }
                catch (System.Exception ex)
                {
                    Debug.LogError("[Usagi Avatar Maker] Failed to build " + path + ": " + ex);
                }
            }
        }

        static string Beside(string path, string name) { return Path.GetDirectoryName(path).Replace('\\', '/') + "/" + name; }

        static string Stamp(string path, byte[] data)
        {
            uint h = 2166136261;
            foreach (var b in data) { h ^= b; h *= 16777619; }
            // The rig bytes alone do not describe a procedural coat. A new
            // marker travels with the re-exported rabbit only. Leave unrelated
            // legacy prefabs (marker 1) and plain projects untouched.
            var seat = Beside(path, "UAMSeat.txt");
            var marker = Beside(path, "UAMFleece.txt");
            var fleeceTag = File.Exists(marker) ? " Fleece " + File.ReadAllText(marker).Trim() : "";
            if (File.Exists(seat)) return "Rabbit " + h.ToString("x8") + " Seat " + File.ReadAllText(seat).Trim() + fleeceTag;
            var revision = File.Exists(marker) ? File.ReadAllText(marker).Trim() : "1";
            return "Rabbit " + h.ToString("x8") + (revision == "1" ? "" : " Fleece " + revision);
        }

        // The maker's axes are x to the nose, y up, z to the animal's right, right-handed.
        // Unity's are z forward, y up, x right, left-handed.
        static Vector3 Point(BinaryReader r) { float x = r.ReadSingle(), y = r.ReadSingle(), z = r.ReadSingle(); return new Vector3(z, y, x); }

        static string Text(BinaryReader r) { return System.Text.Encoding.UTF8.GetString(r.ReadBytes(r.ReadByte())); }

        public static void Build(string path)
        {
            // Texture settings first: a reimport unloads assets that nothing refers to yet.
            Textures(path);
            var data = File.ReadAllBytes(path);
            var r = new BinaryReader(new MemoryStream(data));
            if (System.Text.Encoding.ASCII.GetString(r.ReadBytes(8)) != "USAGIRIG") { Debug.LogError("Not a rabbit rig: " + path); return; }
            int version = r.ReadInt32();
            if (version < 3 || version > Version) { Debug.LogError("This rabbit was written for another version of the importer (data version " + version + ", importer " + Version + "): " + path); return; }
            var name = Text(r);
            float unit = r.ReadSingle();
            float longest = r.ReadSingle() * unit;
            float atlasEdge = r.ReadSingle() * unit;
            float wool = version >= 6 ? r.ReadSingle() : 0f;
            if (!(wool >= 0f && wool <= 1f)) throw new InvalidDataException("Invalid wool fraction");

            var stamp = Stamp(path, data);
            var root = new GameObject(name);
            try
            {
            var armature = new GameObject("Armature").transform;
            armature.SetParent(root.transform, false);
            int boneCount = r.ReadInt32();
            var bones = new Transform[boneCount];
            var bind = new Matrix4x4[boneCount];
            var parents = new int[boneCount];
            var at = new Vector3[boneCount];
            var tips = new Vector3[boneCount];
            for (int i = 0; i < boneCount; i++)
            {
                bones[i] = new GameObject(Text(r)).transform;
                parents[i] = r.ReadInt32();
                at[i] = Point(r) * unit;
                tips[i] = Point(r) * unit;
            }
            // A parent may come later in the list than its child.
            for (int i = 0; i < boneCount; i++) bones[i].SetParent(parents[i] < 0 || parents[i] == i ? armature : bones[parents[i]], false);
            for (int i = 0; i < boneCount; i++) { bones[i].position = at[i]; bind[i] = bones[i].worldToLocalMatrix; }
            for (int i = 0; i < boneCount; i++) bones[i].position = at[i];
            var human = new List<HumanBone>();
            int humanCount = r.ReadInt32();
            for (int i = 0; i < humanCount; i++)
            {
                var humanName = Text(r);
                human.Add(new HumanBone { humanName = humanName, boneName = Text(r), limit = new HumanLimit { useDefaultValues = true } });
            }
            // How each bone turns from the T-pose back to the crouch the rabbit was made in.
            // Mirroring x and z turns a rotation (x, y, z, w) into (-z, -y, -x, w).
            var back = new Quaternion[r.ReadInt32()];
            for (int i = 0; i < back.Length; i++) { float x = r.ReadSingle(), y = r.ReadSingle(), z = r.ReadSingle(), w = r.ReadSingle(); back[i] = new Quaternion(-z, -y, -x, w); }

            int count = r.ReadInt32();
            var positions = new Vector3[count];
            var normals = new Vector3[count];
            var tangents = new Vector4[count];
            var uv = new Vector2[count];
            var weights = new BoneWeight[count];
            for (int i = 0; i < count; i++) positions[i] = Point(r) * unit;
            for (int i = 0; i < count; i++) normals[i] = Point(r);
            // Mirroring the axes turns the bitangent over, hence the handedness of -1.
            for (int i = 0; i < count; i++) { var t = Point(r); tangents[i] = new Vector4(t.x, t.y, t.z, -1f); }
            for (int i = 0; i < count; i++) { float u = r.ReadSingle(), v = r.ReadSingle(); uv[i] = new Vector2(u, v); }
            for (int i = 0; i < count; i++)
            {
                int a = (int)r.ReadSingle(), b = (int)r.ReadSingle(), c = (int)r.ReadSingle(), d = (int)r.ReadSingle();
                weights[i] = new BoneWeight { boneIndex0 = a, boneIndex1 = b, boneIndex2 = c, boneIndex3 = d, weight0 = r.ReadSingle(), weight1 = r.ReadSingle(), weight2 = r.ReadSingle(), weight3 = r.ReadSingle() };
            }
            var mesh = new Mesh { name = "Rabbit Building" };
            if (count > 65535) mesh.indexFormat = IndexFormat.UInt32;
            mesh.vertices = positions;
            mesh.normals = normals;
            mesh.tangents = tangents;
            mesh.uv = uv;
            mesh.boneWeights = weights;
            mesh.bindposes = bind;
            int parts = r.ReadInt32();
            mesh.subMeshCount = parts;
            for (int s = 0; s < parts; s++)
            {
                var indices = new int[r.ReadInt32()];
                // Mirrored axes: swap two corners to keep the faces outward.
                for (int i = 0; i < indices.Length; i += 3) { indices[i] = r.ReadInt32(); indices[i + 2] = r.ReadInt32(); indices[i + 1] = r.ReadInt32(); }
                mesh.SetTriangles(indices, s);
            }
            int shapes = r.ReadInt32();
            for (int s = 0; s < shapes; s++)
            {
                var shape = Text(r);
                var deltas = new Vector3[count];
                for (int i = 0; i < count; i++) deltas[i] = Point(r) * unit;
                mesh.AddBlendShapeFrame(shape, 100f, deltas, null, null);
            }
            mesh.RecalculateBounds();
            mesh = Save(mesh, Beside(path, "Rabbit Mesh.asset"));

            var coat = AssetDatabase.LoadAssetAtPath<Texture2D>(Beside(path, "Coat.png"));
            var length = AssetDatabase.LoadAssetAtPath<Texture2D>(Beside(path, "FurLength.png"));
            var lay = AssetDatabase.LoadAssetAtPath<Texture2D>(Beside(path, "FurLay.png"));
            var small = AssetDatabase.LoadAssetAtPath<Texture2D>(Beside(path, "Parts.png"));

            var fur = Shader.Find(FurShader);
            var plain = Shader.Find(PlainShader);
            if (fur == null || plain == null)
                Debug.LogWarning("lilToon was not found, so " + name + " is shown without fur. Install lilToon (https://lilxyzw.github.io/lilToon/) and choose Assets > Reimport on " + path + ".");
            var coatMaterial = new Material(fur != null ? fur : Shader.Find("Standard")) { name = "Coat" };
            coatMaterial.mainTexture = coat;
            if (fur != null)
            {
                coatMaterial.SetTexture("_FurLengthMask", length);
                coatMaterial.SetTexture("_FurVectorTex", lay);
                coatMaterial.SetFloat("_FurVectorScale", 1f);
                coatMaterial.SetVector("_FurVector", new Vector4(0f, 0f, 1f, longest));
                coatMaterial.SetFloat("_FurLayerNum", 3f);
                coatMaterial.SetFloat("_FurGravity", 0f);
                coatMaterial.SetFloat("_FurAO", 0.2f);
                coatMaterial.SetFloat("_FurRootOffset", -1f + .30f*wool);
                // Keep a dense core but let the two-pass shader blend the longer tips.
                if (wool > 0f && coatMaterial.HasProperty("_FurCutoutLength"))
                    coatMaterial.SetFloat("_FurCutoutLength", Mathf.Lerp(.8f, .39f, wool));
                if (wool > 0f) coatMaterial.SetFloat("_FurRandomize", .34f*wool);
                coatMaterial.SetFloat("_Cutoff", 0.001f);
                // Mix the spacing, not the count. With the 128px mask the
                // short-coat repeat averages away at portrait distance.
                float repeats = 1f / Mathf.Lerp(1f/NoisePerMetre, 1f/7f, wool);
                coatMaterial.SetTextureScale("_FurNoiseMask", Vector2.one * repeats * atlasEdge);
                var noise = AssetDatabase.FindAssets("lil_noise_fur t:Texture2D").Select(AssetDatabase.GUIDToAssetPath).OrderBy(p => p.Length).FirstOrDefault();
                if (noise != null) coatMaterial.SetTexture("_FurNoiseMask", AssetDatabase.LoadAssetAtPath<Texture2D>(noise));
            }
            if (fur != null) Shade(coatMaterial);
            coatMaterial = Save(coatMaterial, Beside(path, "Coat.mat"));
            var partsMaterial = new Material(plain != null ? plain : Shader.Find("Standard")) { name = "Parts" };
            partsMaterial.mainTexture = small;
            if (plain != null) Shade(partsMaterial);
            partsMaterial = Save(partsMaterial, Beside(path, "Parts.mat"));

            var body = new GameObject("Body");
            body.transform.SetParent(root.transform, false);
            var skin = body.AddComponent<SkinnedMeshRenderer>();
            skin.sharedMesh = mesh;
            skin.bones = bones;
            skin.rootBone = bones[0];
            skin.sharedMaterials = new[] { coatMaterial, partsMaterial };
            skin.localBounds = mesh.bounds;
            skin.updateWhenOffscreen = false;
            AnimationClip[] sitClips = null;
            if (human.Count > 0)
            {
                // The data is in a T-pose, which is what Unity takes as the reference pose of a Humanoid.
                var description = new HumanDescription
                {
                    human = human.ToArray(),
                    skeleton = root.GetComponentsInChildren<Transform>().Select(t => new SkeletonBone { name = t.name, position = t.localPosition, rotation = t.localRotation, scale = t.localScale }).ToArray(),
                    upperArmTwist = 0.5f, lowerArmTwist = 0.5f, upperLegTwist = 0.5f, lowerLegTwist = 0.5f,
                    armStretch = 0.05f, legStretch = 0.05f, feetSpacing = 0f, hasTranslationDoF = false,
                };
                var avatar = AvatarBuilder.BuildHumanAvatar(root, description);
                avatar.name = name + " Avatar";
                if (!avatar.isValid || !avatar.isHuman)
                    throw new System.InvalidOperationException("Unity did not accept " + name + " as a Humanoid: " + path);
                avatar = Save(avatar, Beside(path, "Rabbit Avatar.asset"));
                var animator = root.AddComponent<Animator>();
                animator.avatar = avatar;
                if (back.Length == boneCount)
                {
                    sitClips = Sitting(root, avatar, skin, bones, parents, back)
                        .Select(c => Save(c, Beside(path, c.name + ".anim"))).ToArray();
                    animator.runtimeAnimatorController = SeatController(path, sitClips);
                }
            }
            if (version >= 4 && human.Count == 0)
            {
                root.AddComponent<Animator>();
                MotionBounds(skin);
                Gestures(r, path, root, skin, bones, parents, unit, version);
            }
            else
            {
                if (human.Count > 0 && File.Exists(Beside(path, "UAMFleece.txt")) && skin.sharedMaterials[0].HasProperty("_FurLengthMask"))
                {
                    var builder = typeof(RigImporter).Assembly.GetType("UsagiNetwork.Lagomorphs.UAMCoatBuilder");
                    var apply = builder?.GetMethod("ApplyHumanoid", new[] { typeof(SkinnedMeshRenderer), typeof(string) });
                    if (apply == null || Shader.Find("USAGI.NETWORK/UAM Fleece") == null ||
                        GraphicsSettings.currentRenderPipeline != null)
                        Debug.LogWarning("UAM Fleece unavailable. Using lilToon. Import all files in a Built-in project.");
                    else apply.Invoke(null, new object[] { skin, Path.GetDirectoryName(path).Replace('\\', '/') });
                }
                PrefabUtility.SaveAsPrefabAsset(root, Beside(path, "Rabbit.prefab"));
                if (human.Count > 0)
                {
                    var vrc = System.Type.GetType("UsagiNetwork.Lagomorphs.VRChatBuilder")?.GetMethod("Build");
                    if (vrc != null) vrc.Invoke(null, new object[] { path, name, root, skin, bones, tips, sitClips });
                }
            }
            mesh.name = stamp;
            EditorUtility.SetDirty(mesh);
            AssetDatabase.SaveAssets();
            Debug.Log("Built " + name + " at " + Beside(path, "Rabbit.prefab"));
            }
            finally
            {
                Object.DestroyImmediate(root);
            }
        }

        // Humanoid foot IK would pull both ankles toward missing IK targets.
        // Keep the fitted joint rotations, including the rabbit's folded hocks.
        // Finish each one-second motion before acting on a changed request.
        static AnimatorController SeatController(string path, AnimationClip[] clips)
        {
            string asset = Beside(path, "Rabbit Posture.controller");
            var existing = AssetDatabase.LoadAssetAtPath<AnimatorController>(asset);
            if (existing != null) AssetDatabase.DeleteAsset(asset);
            var controller = AnimatorController.CreateAnimatorControllerAtPath(asset);
            controller.AddParameter("Sit", AnimatorControllerParameterType.Bool);
            var machine = controller.layers[0].stateMachine;
            AnimatorState State(string name, AnimationClip clip, int row)
            {
                var state = machine.AddState(name, new Vector3(300, row * 80, 0));
                state.motion = clip;
                state.iKOnFeet = false;
                return state;
            }
            var stand = State("Standing", clips[1], 0);
            stand.speed = 0;
            var down = State("Sit Down", clips[1], 1);
            var sit = State("Sitting", clips[0], 2);
            var up = State("Stand Up", clips[2], 3);
            machine.defaultState = stand;
            void Link(AnimatorState from, AnimatorState to, bool finish, bool request)
            {
                var transition = from.AddTransition(to);
                transition.hasExitTime = finish;
                transition.exitTime = 1;
                transition.duration = 0;
                if (!finish) transition.AddCondition(request ? AnimatorConditionMode.If : AnimatorConditionMode.IfNot, 0, "Sit");
            }
            Link(stand, down, false, true);
            Link(down, sit, true, true);
            Link(sit, up, false, false);
            Link(up, stand, true, false);
            return controller;
        }

        // The rabbit's own sitting pose as Humanoid clips: sitting, the way down to it, and the way
        // up from it. A Humanoid sits like a person on a chair; a rabbit sits on four feet, the way
        // it was generated before it was stood up for the T-pose. The bones are turned back to
        // that, and Unity reads the result as its muscles: those values, with the body's place and
        // turn, are the sitting clip. Several go past the usual range of -1 to 1 (the spine most),
        // which a clip may hold. The body is set down so that the lowest point of the paws is on
        // the ground; the upright legs are short, so the coat of the belly and rump gets there
        // first, and gives way by `Press` of the height before it carries the rabbit. Bones that are not human bones, the tail above all, are given as plain
        // rotations.
        //
        // Blending from a standing clip straight into the sitting one lowers the body at an even
        // pace while the legs fold late, and the feet pass through the ground on the way. So the
        // way down is a clip of its own. At each moment the muscles are part of the way from
        // standing (the T-pose with the arms lowered) to sitting, slow at both ends, and the body
        // is at the height that puts the lowest point of the skin on the ground. The way up is the
        // same moments in the other order.
        const float Press = .06f;

        static AnimationClip[] Sitting(GameObject root, Avatar avatar, SkinnedMeshRenderer skin, Transform[] bones, int[] parents, Quaternion[] back)
        {
            using var handler = new HumanPoseHandler(avatar, root.transform);
            var standing = new HumanPose();
            handler.GetHumanPose(ref standing);
            var stoodAt = bones.Select(b => b.localPosition).ToArray();
            var stood = bones.Select(b => b.localRotation).ToArray();
            var world = bones.Select(b => b.rotation).ToArray();
            // Parents before children, whatever the order of the list. Guard against malformed cycles.
            int Depth(int i)
            {
                int d = 0, cur = i;
                while (d < bones.Length && cur >= 0 && cur < parents.Length && parents[cur] >= 0 && parents[cur] != cur)
                {
                    cur = parents[cur];
                    d++;
                }
                return d;
            }
            var order = Enumerable.Range(0, bones.Length).OrderBy(Depth).ToArray();
            var rear = bones.Select(b => b.name.StartsWith("Foot.") || b.name.StartsWith("HindToe")).ToArray();
            var front = bones.Select(b => b.name.StartsWith("Hand.") || b.name.StartsWith("ForeToe")).ToArray();
            var weights = skin.sharedMesh.boneWeights;
            float press = Press * skin.sharedMesh.bounds.size.y;
            // How low a point of the skin reaches for the ground: the coat of the body gives way.
            float Reach(Vector3[] v, int i)
            {
                int j = weights[i].boneIndex0;
                return skin.transform.TransformPoint(v[i]).y + (rear[j] || front[j] ? 0f : press);
            }
            // Sets the body down on the ground as it is posed, and gives the height Unity reads for it.
            System.Func<float> setDown = () =>
            {
                var baked = new Mesh();
                skin.BakeMesh(baked);
                var skinned = baked.vertices;
                float lowest = Enumerable.Range(0, skinned.Length).Min(i => Reach(skinned, i));
                Object.DestroyImmediate(baked);
                bones[order[0]].position -= Vector3.up * lowest;
                var read = new HumanPose();
                handler.GetHumanPose(ref read);
                return read.bodyPosition.y;
            };
            foreach (int i in order) bones[i].rotation = back[i] * world[i];
            // Conversion to a T-pose changes the distance from each paw to
            // its sole. Balance the fore paws against whatever carries the
            // rear, the feet or the rump, on the actual skin, preserving the way
            // every paw lies and the knee bend.
            var ankles = bones.Where(b => b.name.StartsWith("Foot.") || b.name.StartsWith("Hand.")).ToArray();
            var sole = ankles.Select(b => b.rotation).ToArray();
            var contact = new Mesh();
            try
            {
                for (int pass = 0; pass < 8 && ankles.Length == 4; pass++)
                {
                    skin.BakeMesh(contact);
                    var v = contact.vertices;
                    int fore = -1, hind = -1;
                    for (int i = 0; i < v.Length; i++)
                    {
                        int j = weights[i].boneIndex0;
                        if (front[j]) { if (fore < 0 || Reach(v, i) < Reach(v, fore)) fore = i; }
                        else if (hind < 0 || Reach(v, i) < Reach(v, hind)) hind = i;
                    }
                    if (fore < 0 || hind < 0) break;
                    float span = v[fore].z - v[hind].z;
                    if (span <= .001f) break;
                    float angle = Mathf.Atan2(Reach(v, fore) - Reach(v, hind), span) * Mathf.Rad2Deg;
                    if (Mathf.Abs(angle) < .01f) break;
                    bones[order[0]].rotation = Quaternion.AngleAxis(Mathf.Clamp(angle,-10,10),Vector3.right) * bones[order[0]].rotation;
                    for (int j = 0; j < ankles.Length; j++) ankles[j].rotation = sole[j];
                }
            }
            finally { Object.DestroyImmediate(contact); }
            setDown();
            var sit = new HumanPose();
            handler.GetHumanPose(ref sit);
            // Over the same spot as the standing rabbit.
            sit.bodyPosition = new Vector3(standing.bodyPosition.x, sit.bodyPosition.y, standing.bodyPosition.z);
            var animator = root.GetComponent<Animator>();
            var humanBones = new HashSet<Transform>(System.Enum.GetValues(typeof(HumanBodyBones)).Cast<HumanBodyBones>().Where(b => b != HumanBodyBones.LastBone).Select(b => animator.GetBoneTransform(b)).Where(t => t != null));
            // The bones a clip has to turn by name, and how they are turned when sitting.
            var free = Enumerable.Range(0, bones.Length).Where(i => !humanBones.Contains(bones[i]) && Quaternion.Angle(bones[i].localRotation, stood[i]) >= 0.01f).ToArray();
            var sat = free.Select(i => bones[i].localRotation).ToArray();
            var stand = new HumanPose { bodyPosition = standing.bodyPosition, bodyRotation = standing.bodyRotation, muscles = (float[])standing.muscles.Clone() };
            foreach (var arm in new[] { "Left Arm Down-Up", "Right Arm Down-Up" }) stand.muscles[System.Array.IndexOf(HumanTrait.MuscleName, arm)] = -0.6f;

            // Keep the midpoint of the ankles over its standing position.
            // HumanPose translations are in units of the avatar's human scale.
            var left = animator.GetBoneTransform(HumanBodyBones.LeftFoot);
            var right = animator.GetBoneTransform(HumanBodyBones.RightFoot);
            var feet = new[] { left, right };
            var footEnd = feet.Select(b => b.rotation).ToArray();
            var footStart = feet.Select(b => world[System.Array.IndexOf(bones, b)]).ToArray();
            var ankleAxes = Enumerable.Range(0, HumanTrait.MuscleCount)
                .Where(i => HumanTrait.MuscleName[i].Contains(" Foot ")).ToArray();
            var fitted = new HumanPose();
            Vector3 anchor = Vector3.zero;
            const int steps = 24;
            var down = new List<(HumanPose pose, Quaternion[] turned)>();
            for (int k = 0; k <= steps; k++)
            {
                float s = k / (float)steps;
                s = s * s * (3f - 2f * s);
                var at = new HumanPose
                {
                    bodyPosition = Vector3.Lerp(stand.bodyPosition, sit.bodyPosition, s),
                    bodyRotation = Quaternion.Slerp(stand.bodyRotation, sit.bodyRotation, s),
                    muscles = stand.muscles.Select((m, n) => Mathf.LerpUnclamped(m, sit.muscles[n], s)).ToArray(),
                };
                var turned = free.Select((i, n) => Quaternion.Slerp(stood[i], sat[n], s)).ToArray();
                handler.SetHumanPose(ref at);
                // Interpolating the hip and knee muscles independently tips the
                // long foot onto its toes. Fit only the ankle axes in world space.
                if (k > 0 && k < steps)
                {
                    for (int j = 0; j < feet.Length; j++)
                        feet[j].rotation = Quaternion.Slerp(footStart[j], footEnd[j], s);
                    handler.GetHumanPose(ref fitted);
                    foreach (int axis in ankleAxes) at.muscles[axis] = fitted.muscles[axis];
                    handler.SetHumanPose(ref at);
                }
                for (int n = 0; n < free.Length; n++) bones[free[n]].localRotation = turned[n];
                var centre = (left.position + right.position) * .5f;
                if (k == 0) anchor = centre;
                var shift = (anchor - centre) / animator.humanScale;
                at.bodyPosition = new Vector3(at.bodyPosition.x + shift.x, setDown(), at.bodyPosition.z + shift.z);
                down.Add((at, turned));
            }
            for (int i = 0; i < bones.Length; i++) { bones[i].localRotation = stood[i]; bones[i].localPosition = stoodAt[i]; }

            var paths = free.Select(i => AnimationUtility.CalculateTransformPath(bones[i], root.transform)).ToArray();
            var still = new List<(HumanPose pose, Quaternion[] turned)> { down[steps], down[steps] };
            var up = Enumerable.Reverse(down).ToList();
            return new[] { Clip("Rabbit Sit", true, paths, still), Clip("Rabbit Sit Down", false, paths, down), Clip("Rabbit Stand Up", false, paths, up) };
        }

        static void MotionBounds(SkinnedMeshRenderer skin)
        {
            var bounds = skin.sharedMesh.bounds;
            bounds.Expand(2f * bounds.size.magnitude);
            skin.localBounds = bounds;
        }

        // Under a raised forearm the seated normals turn away from the actual
        // surface. Estimate its direction over a few connected triangles in
        // the lifted pose. UV duplicates share a normal, touching sheets do not.
        // Pull the lighting error back through the transpose of the skinning
        // rotation. Unlike an inverse this stays bounded at a folded joint.
        static void WashNormals(Mesh mesh, string shape, int arm, int chest,
                                Vector3[] points, Quaternion[] turns)
        {
            var vertices = mesh.vertices;
            var normals = mesh.normals;
            var weights = mesh.boneWeights;
            var bind = mesh.bindposes;
            var transforms = new Matrix4x4[bind.Length];
            for (int b = 0; b < bind.Length; b++)
                transforms[b] = Matrix4x4.TRS(points[b], turns[b], Vector3.one) * bind[b];
            int count = vertices.Length;
            var first = new Dictionary<Vector3,int>();
            var root = new int[count];
            var posed = new Vector3[count];
            var mask = new float[count];
            var active = new List<int>();
            for (int i = 0; i < count; i++)
            {
                var v = vertices[i];
                if (first.TryGetValue(v, out root[i])) continue;
                first.Add(v, i);
                root[i] = i;
                var w = weights[i];
                float Share(int b) => w.boneIndex0 == b ? w.weight0 : w.boneIndex1 == b ? w.weight1 :
                    w.boneIndex2 == b ? w.weight2 : w.boneIndex3 == b ? w.weight3 : 0f;
                mask[i] = Mathf.SmoothStep(0f, 1f, Mathf.Min(Share(arm), Share(chest)) / .16f);
                if (mask[i] > 0f) active.Add(i);
                posed[i] = transforms[w.boneIndex0].MultiplyPoint3x4(v) * w.weight0
                         + transforms[w.boneIndex1].MultiplyPoint3x4(v) * w.weight1
                         + transforms[w.boneIndex2].MultiplyPoint3x4(v) * w.weight2
                         + transforms[w.boneIndex3].MultiplyPoint3x4(v) * w.weight3;
            }
            var area = new Vector3[count];
            var links = new List<int>[count];
            foreach (int i in active) links[i] = new List<int>();
            var tris = mesh.GetTriangles(0);
            for (int k = 0; k < tris.Length; k += 3)
            {
                int a = root[tris[k]], b = root[tris[k+1]], c = root[tris[k+2]];
                var face = Vector3.Cross(posed[b]-posed[a], posed[c]-posed[a]);
                area[a] += face; area[b] += face; area[c] += face;
                links[a]?.Add(b); links[a]?.Add(c);
                links[b]?.Add(c); links[b]?.Add(a);
                links[c]?.Add(a); links[c]?.Add(b);
            }
            for (int i = 0; i < count; i++) area[i].Normalize();
            var delta = new Vector3[count];
            for (int pass = 0; pass < 4; pass++)
            {
                foreach (int i in active)
                {
                    var sum = Vector3.zero;
                    foreach (int j in links[i]) sum += area[j];
                    delta[i] = (area[i]*links[i].Count + sum).normalized;
                }
                foreach (int i in active) area[i] = delta[i];
            }
            foreach (int i in active)
            {
                var w = weights[i];
                Vector3 Rotate(Vector3 v, bool back)
                {
                    Vector3 Turn(int b) => (back ? Quaternion.Inverse(turns[b]) : turns[b]) * v;
                    return Turn(w.boneIndex0)*w.weight0 + Turn(w.boneIndex1)*w.weight1
                         + Turn(w.boneIndex2)*w.weight2 + Turn(w.boneIndex3)*w.weight3;
                }
                var n = normals[i];
                var current = Rotate(n, false).normalized;
                var target = area[i];
                delta[i] = Vector3.zero;
                if (Vector3.Dot(current, target) <= 0f) continue;
                var correction = Rotate(target-current, true);
                delta[i] = (n + Vector3.ClampMagnitude(correction, .75f) * (.7f*mask[i])).normalized - n;
            }
            for (int i = 0; i < count; i++) delta[i] = delta[root[i]];
            mesh.AddBlendShapeFrame(shape, 100f, new Vector3[count], delta, null);
            EditorUtility.SetDirty(mesh);
        }

        // A long coat is partly baked into the mesh. At ground contact it
        // has to yield, as do the whisker tips. Fit against the actual
        // weighted vertex heights, never a rotating renderer bounds box.
        static void StretchContact(Mesh mesh, Transform[] bones, Vector4[][] rows,
                                   float unit, System.Action<string,float[]> add)
        {
            var v = mesh.vertices;
            var skin = mesh.boneWeights;
            var groups = bones.Select(b => b.name == "Head" ? 0 :
                b.name == "Chest" || b.name == "Hips" ? 1 : 2).ToArray();
            var names = new[] { "StretchWhiskers", "StretchCoat", "StretchFeet" };
            var active = new List<int>[] { new List<int>(), new List<int>(), new List<int>() };
            Vector4 Row(int i, int k)
            {
                var w = skin[i];
                var r = rows[k];
                return r[w.boneIndex0]*w.weight0 + r[w.boneIndex1]*w.weight1
                     + r[w.boneIndex2]*w.weight2 + r[w.boneIndex3]*w.weight3;
            }
            float Height(int i, int k)
            {
                var r = Row(i,k);
                return Vector3.Dot(v[i], (Vector3)r) + r.w;
            }
            // Broad phase at 10 Hz with a margin, then fit at clip rate.
            for (int i = 0; i < v.Length; i++)
                for (int k = 0; k < rows.Length; k += 6)
                    if (Height(i,k) < .02f*unit)
                    {
                        active[groups[skin[i].boneIndex0]].Add(i);
                        break;
                    }
            for (int g = 0; g < active.Length; g++)
            {
                var delta = new Vector3[v.Length];
                var weight = new float[rows.Length];
                // Spread the bend above the floor. The exponential keeps
                // initially distinct layers in order as the coat settles.
                float band = (g == 2 ? .006f : .045f)*unit;
                bool needed = false;
                foreach (int i in active[g])
                {
                    int peak = 0;
                    float low = Height(i,0);
                    for (int k = 1; k < rows.Length; k++)
                    {
                        float h = Height(i,k);
                        if (h < low) { low = h; peak = k; }
                    }
                    if (low >= band) continue;
                    Vector3 up = (Vector3)Row(i,peak);
                    float lift = band*Mathf.Exp(low/band-1f) - low;
                    delta[i] = up * (lift / Mathf.Max(up.sqrMagnitude, .01f));
                    if (low >= 0f) continue;
                    needed = true;
                    // Each group follows its own contact, including the
                    // two separate passages of the toes under the body.
                    for (int k = 0; k < rows.Length; k++)
                    {
                        float h = Height(i,k);
                        if (h >= 0f) continue;
                        float rise = Vector3.Dot(delta[i], (Vector3)Row(i,k));
                        weight[k] = Mathf.Max(weight[k], 100f*Mathf.Clamp01(-h / Mathf.Max(rise, 1e-8f)));
                    }
                }
                if (!needed) continue;
                mesh.AddBlendShapeFrame(names[g], 100f, delta, null, null);
                add(names[g], weight);
            }
            EditorUtility.SetDirty(mesh);
        }

        // Revolve the same rim and cushion sections as in the maker.
        // Separate geometry keeps scenery out of the avatar mesh and rig.
        static void Support(string path, Transform parent, string name, Vector3 size)
        {
            bool soft = size.z < 0;
            float[] profile = soft
                ? new float[]{0,0,.66f,0,.85f,.06f,.95f,.19f,.99f,.34f,1,.49f,.99f,.52f,1,.55f,.96f,.75f,.86f,.9f,.69f,.97f,.42f,1,0,1}
                : new float[]{0,0,.76f,0,.85f,.045f,.88f,.15f,1.02f,.78f,1.06f,.92f,1.04f,.98f,1,1,.95f,.98f,.93f,.91f,.76f,.28f,.66f,.18f,0,.18f};
            const int sides = 64;
            var vertices = new Vector3[13*sides];
            var faces = new[] { new List<int>(), new List<int>() };
            for (int j = 0; j < 13; j++)
            for (int i = 0; i < sides; i++)
            {
                float a = 2*Mathf.PI*i/sides, radius = profile[2*j]*Mathf.Abs(size.z);
                int u = j*sides+i, v = j*sides+(i+1)%sides;
                vertices[u] = new Vector3(radius*Mathf.Cos(a),profile[2*j+1]*size.y,radius*Mathf.Sin(a));
                if (j == 12) continue;
                var tri = faces[(soft ? j==5 || j==6 : j>=5) ? 1 : 0];
                if (j != 0) tri.AddRange(new[]{u,u+sides,v});
                if (j != 11) tri.AddRange(new[]{v,u+sides,v+sides});
            }
            var mesh = new Mesh { name=name, vertices=vertices, subMeshCount=2 };
            for (int i=0;i<2;i++) mesh.SetTriangles(faces[i],i);
            mesh.RecalculateNormals();
            var prop = new GameObject(name);
            prop.transform.SetParent(parent,false);
            prop.transform.localPosition = Vector3.forward*size.x;
            prop.transform.localScale = Vector3.zero;
            prop.AddComponent<MeshFilter>().sharedMesh = Save(mesh,Beside(path,name+".asset"));
            var colours = soft ? new[]{new Color(.82f,.40f,.32f),new Color(1,.71f,.52f)}
                               : new[]{new Color(.18f,.56f,.49f),new Color(.96f,.91f,.79f)};
            var plain = Shader.Find(PlainShader);
            var shader = plain != null ? plain : Shader.Find("Standard");
            prop.AddComponent<MeshRenderer>().sharedMaterials = colours.Select((colour,i) =>
            {
                var material = new Material(shader){color=colour,name=name+i};
                if (plain != null) Shade(material);
                return Save(material,Beside(path,name+i+".mat"));
            }).ToArray();
        }

        // Resolve complete world samples in the actual hierarchy, including
        // shoulders which occur later than their children in the bone array.
        static void Gestures(BinaryReader r, string path, GameObject root, SkinnedMeshRenderer skin,
                             Transform[] bones, int[] parents, float unit, int version)
        {
            var paths = bones.Select(b => AnimationUtility.CalculateTransformPath(b, root.transform)).ToArray();
            var at = new Vector3[bones.Length];
            var turn = new Quaternion[bones.Length];
            int clips = r.ReadInt32();
            var motion = new List<AnimationClip>();
            var supports = new Dictionary<string,(Vector3 size,float[] scale)>();
            var contacts = new Dictionary<string,float[]>();
            var bind = skin.sharedMesh.bindposes;
            for (int c = 0; c < clips; c++)
            {
                string name = Text(r);
                if (name.Length == 0 || name.Any(ch => !char.IsLetterOrDigit(ch) && ch != ' '))
                    throw new InvalidDataException("Invalid gesture name");
                int fps = r.ReadInt32(), count = r.ReadInt32();
                if (fps != 60 || count < 2 || count > 601) throw new InvalidDataException(name);
                var positions = new Vector3[count, bones.Length];
                var rotations = new Quaternion[count, bones.Length];
                var blink = new float[count];
                var floor = name == "Rabbit Stretch" ? new Vector4[count][] : null;
                var lift = new float[count];
                int right = System.Array.FindIndex(bones, b => b.name == "Hand.R");
                int left = System.Array.FindIndex(bones, b => b.name == "Hand.L");
                var peaks = new float[2];
                var lifted = new Vector3[2][];
                var turned = new Quaternion[2][];
                for (int k = 0; k < count; k++)
                {
                    blink[k] = 100f * r.ReadSingle();
                    for (int i = 0; i < bones.Length; i++)
                    {
                        at[i] = Point(r) * unit;
                        float x = r.ReadSingle(), y = r.ReadSingle(), z = r.ReadSingle(), w = r.ReadSingle();
                        turn[i] = new Quaternion(-z, -y, -x, w);
                    }
                    if (floor != null)
                    {
                        floor[k] = new Vector4[bones.Length];
                        for (int i = 0; i < bones.Length; i++)
                            floor[k][i] = (Matrix4x4.TRS(at[i], turn[i], Vector3.one) * bind[i]).GetRow(1);
                    }
                    if (name == "Rabbit Wash")
                    {
                        lift[k] = at[right].y - at[left].y;
                        int side = lift[k] > 0 ? 1 : 0;
                        if (Mathf.Abs(lift[k]) > peaks[side])
                        {
                            peaks[side] = Mathf.Abs(lift[k]);
                            lifted[side] = (Vector3[])at.Clone();
                            turned[side] = (Quaternion[])turn.Clone();
                        }
                    }
                    for (int i = 0; i < bones.Length; i++)
                    {
                        int p = parents[i];
                        var inv = p < 0 ? Quaternion.identity : Quaternion.Inverse(turn[p]);
                        var q = inv * turn[i];
                        if (k > 0 && Quaternion.Dot(q, rotations[k-1, i]) < 0f)
                            q = new Quaternion(-q.x, -q.y, -q.z, -q.w);
                        rotations[k, i] = q;
                        positions[k, i] = p < 0 ? at[i] : inv * (at[i] - at[p]);
                    }
                }
                if (version >= 5 && r.ReadBoolean())
                {
                    var size = new Vector3(r.ReadSingle(),r.ReadSingle(),r.ReadSingle())*unit;
                    var scale = new float[count];
                    for (int k=0;k<count;k++) scale[k]=r.ReadSingle();
                    supports.Add(name,(size,scale));
                }
                float duration = (count - 1) / (float)fps;
                var clip = new AnimationClip { name = name, frameRate = fps };
                for (int i = 0; i < bones.Length; i++)
                {
                    for (int axis = 0; axis < 3; axis++)
                        clip.SetCurve(paths[i], typeof(Transform), "localPosition." + "xyz"[axis],
                            Curve(count, duration, k => positions[k,i][axis]));
                    for (int axis = 0; axis < 4; axis++)
                        clip.SetCurve(paths[i], typeof(Transform), "localRotation." + "xyzw"[axis],
                            Curve(count, duration, k => rotations[k,i][axis]));
                }
                if (skin.sharedMesh.GetBlendShapeIndex("blink") >= 0)
                    clip.SetCurve(AnimationUtility.CalculateTransformPath(skin.transform, root.transform),
                        typeof(SkinnedMeshRenderer), "blendShape.blink", Curve(count, duration, k => blink[k]));
                // A zero curve also clears the correction when switching clips.
                for (int side = 0; side < 2; side++)
                {
                    string suffix = side == 0 ? ".L" : ".R";
                    string shape = "WashNormal" + suffix;
                    if (peaks[side] > 1e-6f)
                        WashNormals(skin.sharedMesh, shape, System.Array.FindIndex(bones, b => b.name == "Forearm"+suffix),
                            System.Array.FindIndex(bones, b => b.name == "Chest"), lifted[side], turned[side]);
                    var curve = peaks[side] <= 1e-6f ? AnimationCurve.Constant(0f, duration, 0f) :
                        Curve(count, duration, k => 100f * Mathf.SmoothStep(0f, 1f,
                            (side == 0 ? -lift[k] : lift[k]) / peaks[side]));
                    clip.SetCurve(AnimationUtility.CalculateTransformPath(skin.transform, root.transform),
                        typeof(SkinnedMeshRenderer), "blendShape."+shape, curve);
                }
                clip.EnsureQuaternionContinuity();
                if (floor != null) StretchContact(skin.sharedMesh, bones, floor, unit, contacts.Add);
                motion.Add(clip);
            }
            foreach (var clip in motion)
            {
                foreach (var entry in contacts)
                {
                    var curve = clip.name == "Rabbit Stretch"
                        ? Curve(entry.Value.Length, clip.length, k => entry.Value[k])
                        : AnimationCurve.Constant(0f, clip.length, 0f);
                    clip.SetCurve(AnimationUtility.CalculateTransformPath(skin.transform, root.transform),
                        typeof(SkinnedMeshRenderer), "blendShape."+entry.Key, curve);
                }
                if (supports.TryGetValue(clip.name, out var fit))
                {
                    var studio = Object.Instantiate(clip);
                    studio.name = clip.name.Replace("Rabbit ", "Studio ");
                    foreach (string prop in new[]{"Bowl","Cushion"})
                    {
                        var scale = (prop=="Cushion") == (fit.size.z<0)
                            ? Curve(fit.scale.Length, clip.length, k=>fit.scale[k])
                            : AnimationCurve.Constant(0f,clip.length,0f);
                        foreach (char axis in "xyz")
                            studio.SetCurve(prop,typeof(Transform),"localScale."+axis,scale);
                    }
                    Save(studio,Beside(path,studio.name+".anim"));
                }
                Save(clip, Beside(path, clip.name + ".anim"));
            }
            if (File.Exists(Beside(path,"UAMFleece.txt")) && skin.sharedMaterials[0].HasProperty("_FurLengthMask"))
            {
                // The optional class is absent from plain lilToon packages.
                var builder = typeof(RigImporter).Assembly.GetType("UsagiNetwork.Lagomorphs.UAMCoatBuilder");
                var apply = builder?.GetMethod("Apply", new[] { typeof(SkinnedMeshRenderer), typeof(string) });
                if (apply == null || Shader.Find("USAGI.NETWORK/UAM Fleece") == null ||
                    GraphicsSettings.currentRenderPipeline != null)
                    Debug.LogWarning("UAM Fleece unavailable. Using lilToon. Import all files in a Built-in project.");
                else apply.Invoke(null,new object[]{skin,Path.GetDirectoryName(path).Replace('\\','/')});
            }
            PrefabUtility.SaveAsPrefabAsset(root,Beside(path,"Rabbit.prefab"));
            if (supports.Count == 0) return;
            foreach (var fit in supports.Values)
                Support(path,root.transform,fit.size.z<0 ? "Cushion" : "Bowl",fit.size);
            PrefabUtility.SaveAsPrefabAsset(root,Beside(path,"Studio.prefab"));
        }

        static AnimationCurve Curve(int count, float duration, System.Func<int, float> value)
        {
            var keys = new Keyframe[count];
            for (int k = 0; k < count; k++)
                keys[k] = new Keyframe(duration * k / (count - 1), value(k));
            // Keep constant bindings so switching clips resets inactive joints.
            if (keys.All(key => Mathf.Abs(key.value - keys[0].value) < 1e-6f))
                return AnimationCurve.Constant(0f, duration, keys[0].value);
            var line = new AnimationCurve(keys);
            for (int k = 0; k < count; k++) line.SmoothTangents(k, 0f);
            return line;
        }

        // The original one-second Humanoid sitting transitions.
        static AnimationClip Clip(string name, bool loop, string[] paths, List<(HumanPose pose, Quaternion[] turned)> moments)
        {
            var clip = new AnimationClip { name = name };
            System.Action<string, System.Type, string, System.Func<int, float>> curve = (path, type, property, value) =>
            {
                clip.SetCurve(path, type, property, Curve(moments.Count, 1f, value));
            };
            // A rotation and its negative are the same turn; a curve between them is not.
            System.Func<IEnumerable<Quaternion>, Quaternion[]> even = turns =>
            {
                var list = turns.ToArray();
                for (int k = 1; k < list.Length; k++) if (Quaternion.Dot(list[k - 1], list[k]) < 0f) list[k] = new Quaternion(-list[k].x, -list[k].y, -list[k].z, -list[k].w);
                return list;
            };
            var fingers = new[] { "Thumb", "Index", "Middle", "Ring", "Little" };
            for (int m = 0; m < HumanTrait.MuscleCount; m++)
            {
                // The rabbit has no human fingers, and a clip names those muscles differently.
                if (fingers.Any(HumanTrait.MuscleName[m].Contains)) continue;
                int muscle = m;
                curve("", typeof(Animator), HumanTrait.MuscleName[m], k => moments[k].pose.muscles[muscle]);
            }
            var bodyTurn = even(moments.Select(m => m.pose.bodyRotation));
            for (int c = 0; c < 3; c++) { int axis = c; curve("", typeof(Animator), "RootT." + "xyz"[c], k => moments[k].pose.bodyPosition[axis]); }
            for (int c = 0; c < 4; c++) { int axis = c; curve("", typeof(Animator), "RootQ." + "xyzw"[c], k => bodyTurn[k][axis]); }
            for (int n = 0; n < paths.Length; n++)
            {
                int bone = n;
                var turn = even(moments.Select(m => m.turned[bone]));
                for (int c = 0; c < 4; c++) { int axis = c; curve(paths[n], typeof(Transform), "localRotation." + "xyzw"[c], k => turn[k][axis]); }
            }
            var settings = AnimationUtility.GetAnimationClipSettings(clip);
            settings.loopTime = loop;
            // The body's rise and fall, place and turn belong to the pose: left as movement of the
            // whole avatar, they would be dropped or would carry it off the spot.
            settings.loopBlendOrientation = true;
            settings.loopBlendPositionY = true;
            settings.loopBlendPositionXZ = true;
            settings.keepOriginalOrientation = true;
            settings.keepOriginalPositionY = true;
            settings.keepOriginalPositionXZ = true;
            AnimationUtility.SetAnimationClipSettings(clip, settings);
            return clip;
        }

        // The maker lights a surface from 0.45 of its colour, facing away from the key light, up to
        // about 0.9 facing it, on display values. Here: a shadow of half the colour, blended in
        // over the whole unlit-to-lit half of lilToon's half-Lambert term, with no second shadow or tint.
        static void Shade(Material material)
        {
            material.SetFloat("_UseShadow", 1f);
            material.SetFloat("_ShadowStrength", 1f);
            material.SetColor("_ShadowColor", new Color(0.5f, 0.5f, 0.5f, 1f));
            material.SetFloat("_ShadowBorder", 0.75f);
            material.SetFloat("_ShadowBlur", 0.5f);
            material.SetColor("_Shadow2ndColor", new Color(0f, 0f, 0f, 0f));
            material.SetColor("_ShadowBorderColor", new Color(0f, 0f, 0f, 1f));
            material.SetFloat("_ShadowReceive", 0f);
        }

        // Keep the asset's identity when building again, so that scenes keep their references.
        internal static T Save<T>(T made, string path) where T : Object
        {
            var old = AssetDatabase.LoadAssetAtPath<T>(path);
            if (old == null) { AssetDatabase.CreateAsset(made, path); return made; }
            EditorUtility.CopySerialized(made, old);
            EditorUtility.SetDirty(old);
            Object.DestroyImmediate(made);
            return old;
        }

        static void Textures(string path)
        {
            // lilToon reads the noise of the strands, which repeats, with the sampler of the coat.
            Texture(Beside(path, "Coat.png"), true, false, TextureWrapMode.Repeat);
            Texture(Beside(path, "FurLength.png"), false, false);
            Texture(Beside(path, "FurLay.png"), false, true);
            Texture(Beside(path, "Parts.png"), true, false);
        }

        static void Texture(string path, bool colour, bool normal, TextureWrapMode wrap = TextureWrapMode.Clamp)
        {
            var importer = AssetImporter.GetAtPath(path) as TextureImporter;
            if (importer == null) { Debug.LogError("Missing texture: " + path); return; }
            var type = normal ? TextureImporterType.NormalMap : TextureImporterType.Default;
            if (importer.textureShape != TextureImporterShape.Texture2D || importer.textureType != type || importer.sRGBTexture != colour || importer.wrapMode != wrap || importer.maxTextureSize != 2048 || importer.textureCompression != TextureImporterCompression.Compressed || !importer.streamingMipmaps || importer.mipmapFilter != TextureImporterMipFilter.KaiserFilter)
            {
                importer.textureType = type;
                importer.textureShape = TextureImporterShape.Texture2D;
                importer.sRGBTexture = colour;
                importer.wrapMode = wrap;
                importer.maxTextureSize = 2048;
                importer.alphaSource = TextureImporterAlphaSource.None;
                importer.mipmapEnabled = true;
                importer.streamingMipmaps = true;
                importer.mipmapFilter = TextureImporterMipFilter.KaiserFilter;
                importer.textureCompression = TextureImporterCompression.Compressed;
                importer.SaveAndReimport();
            }
        }
    }
}
#endif
