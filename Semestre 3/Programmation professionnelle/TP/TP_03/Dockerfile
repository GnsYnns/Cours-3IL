FROM maven:3.9.11-amazoncorretto-21
RUN yum update -y && yum install -y gtk3 mesa-libGL libX11 libXtst libXrender libXi alsa-lib dejavu-sans-fonts && yum clean all
WORKDIR /app
COPY pom.xml .
RUN mvn -q dependency:go-offline
COPY src ./src
RUN mvn -q test package
ENTRYPOINT ["mvn", "-q", "javafx:run"]
