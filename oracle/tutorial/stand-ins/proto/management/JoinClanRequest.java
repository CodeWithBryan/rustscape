// Stand-in for the generated JoinClanRequest message: newBuilder(), the builder's clanName and username (Kotlin
// properties), build(); the message describes itself as "JoinClanRequest(clanName, username)" for the publish record.
package proto.management;
public final class JoinClanRequest {
 private final String clanName,username;
 JoinClanRequest(String c,String u){clanName=c;username=u;}
 public static Builder newBuilder(){return new Builder();}
 @Override public String toString(){return "JoinClanRequest("+clanName+", "+username+")";}
 public static final class Builder {
  private String clanName="",username="";
  public String getClanName(){return clanName;}public void setClanName(String v){clanName=v;}
  public String getUsername(){return username;}public void setUsername(String v){username=v;}
  public JoinClanRequest build(){return new JoinClanRequest(clanName,username);}
 }
}
