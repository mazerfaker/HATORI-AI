#include <jni.h>
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>
#include <exception>
using callback_t=int (*)(const uint8_t*,size_t,void*);
extern "C" int hatoriel_local_generate(const char*,const char* const*,const char* const*,size_t,int32_t,int32_t,callback_t,void*,char*,size_t);
namespace {
struct Callback{JNIEnv* env;jobject self;jmethodID method;};
int callback(const uint8_t* bytes,size_t n,void* opaque){
 auto& c=*static_cast<Callback*>(opaque);
 if(c.env->ExceptionCheck()||n>262144)return 0;
 jbyteArray value=nullptr;
 if(bytes&&n){value=c.env->NewByteArray(static_cast<jsize>(n));if(!value)return 0;c.env->SetByteArrayRegion(value,0,static_cast<jsize>(n),reinterpret_cast<const jbyte*>(bytes));}
 jboolean result=JNI_FALSE;
 if(!c.env->ExceptionCheck())result=c.env->CallBooleanMethod(c.self,c.method,value);
 if(value)c.env->DeleteLocalRef(value);
 return !c.env->ExceptionCheck()&&result==JNI_TRUE;
}
jbyteArray error(JNIEnv* env,const char* value){
 if(env->ExceptionCheck())return nullptr;
 auto n=static_cast<jsize>(std::strlen(value));auto out=env->NewByteArray(n);
 if(out)env->SetByteArrayRegion(out,0,n,reinterpret_cast<const jbyte*>(value));
 return out;
}
bool read(JNIEnv* env,jbyteArray input,std::string& out,size_t max){
 if(!input)return false;auto n=env->GetArrayLength(input);
 if(n<0||size_t(n)>max)return false;
 out.resize(n);if(n)env->GetByteArrayRegion(input,0,n,reinterpret_cast<jbyte*>(out.data()));
 return !env->ExceptionCheck()&&out.find('\0')==std::string::npos;
}
}
extern "C" JNIEXPORT jbyteArray JNICALL Java_com_hatoriel_app_LocalRuntime_nativeGenerate(JNIEnv* env,jobject self,jbyteArray path,jobjectArray roles,jobjectArray contents,jint context,jint threads){
 try{
  if(!roles||!contents)return error(env,"Missing messages");
  auto n=env->GetArrayLength(roles);
  if(n<2||n>33||env->GetArrayLength(contents)!=n)return error(env,"Invalid messages");
  std::string model;if(!read(env,path,model,4096)||model.empty())return error(env,"Invalid model path");
  std::vector<std::string> r(n),c(n);std::vector<const char*> rp,cp;size_t total=0;
  for(jsize i=0;i<n;i++){
   auto a=static_cast<jbyteArray>(env->GetObjectArrayElement(roles,i));
   auto b=static_cast<jbyteArray>(env->GetObjectArrayElement(contents,i));
   bool ok=read(env,a,r[i],16)&&read(env,b,c[i],262144);
   if(a)env->DeleteLocalRef(a);if(b)env->DeleteLocalRef(b);
   if(!ok)return error(env,"Invalid UTF-8 message bytes");
   total+=c[i].size();if(total>262144)return error(env,"Prompt too large");
   if(i==0?r[i]!="system":r[i]!="user"&&r[i]!="assistant")return error(env,"Invalid role");
   rp.push_back(r[i].c_str());cp.push_back(c[i].c_str());
  }
  if(r.back()!="user")return error(env,"Missing user turn");
  auto cls=env->GetObjectClass(self);if(!cls)return nullptr;
  auto method=env->GetMethodID(cls,"accept","([B)Z");env->DeleteLocalRef(cls);if(!method)return nullptr;
  Callback cb{env,self,method};char message[1024]={};
  int rc=hatoriel_local_generate(model.c_str(),rp.data(),cp.data(),n,context,threads,callback,&cb,message,sizeof(message));
  if(env->ExceptionCheck())return nullptr;
  return rc?error(env,message[0]?message:"Local runtime failed"):nullptr;
 }catch(const std::exception& e){return error(env,e.what());}catch(...){return error(env,"JNI error");}
}
